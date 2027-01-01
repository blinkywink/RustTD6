//! The mailbox's letters (docs/dev/MAILBOX.md): one public JSON file on the catalogue repo's
//! `community` branch, read once per game start in the background, its last good copy kept in
//! `<data>/mailbox.json`. What a player read or deleted is in their profile, by letter id.
//!
//! BTD6 58.2's rules (MailboxScreen, MailboxLetter, MailboxButton), kept here: a letter is new until
//! it is opened (Btd6Player's seen messages, +0x640: ShowMessageEvents' open handler adds its id);
//! only an opened one can be deleted (MailboxLetter.Bind: CanDelete = seen and not new), and a
//! deleted one never shows again (+0x648); new letters stand first, then the newest
//! (SortMessages: OrderBy the pip hidden, ThenByDescending ReceivedTime); one without a title or a
//! text isn't shown; the main menu's pip and glow show while any letter shown is new
//! (MailboxButton.CheckForNewMailAndPip).
//!
//! Ours (DEVIATIONS.md): letters dated before a player's first start count as read.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{mpsc, Mutex};
use std::time::Duration;

/// The file, under community_index::BRANCH_URL.
pub const FILE: &str = "mailbox/mail.json";
const SAVED: &str = "mailbox.json";
const MAX_FILE: u64 = 256 * 1024;
const MAX_LETTERS: usize = 200;
const TIMEOUT: Duration = Duration::from_secs(15);
const DAY: i64 = 86_400;
/// 2026-12-01: no player's first start with a mailbox was before it (a clock that says so is wrong).
const BORN: i64 = 1_796_083_200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Generic,
    PatchNotes,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub title: String,
    pub text: String,
    /// The link button's own words.
    pub link: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Letter {
    pub id: String,
    pub kind: Kind,
    /// Unix seconds; a date without a time is its first second (UTC).
    pub date: i64,
    /// Only a day was given.
    whole_day: bool,
    pub english: Words,
    /// By language (`language_key`).
    translations: BTreeMap<String, Words>,
    pub url: Option<String>,
    min: Option<Vec<u64>>,
    max: Option<Vec<u64>>,
    /// The first second it no longer shows.
    expires: Option<i64>,
}

/// The file as read: its letters, and every id in it (also of letters this version doesn't show).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mail {
    pub letters: Vec<Letter>,
    ids: BTreeSet<String>,
}

/// The player's side of it (local-profile.json "mail").
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Unix seconds of the first start; what is dated before counts as read.
    pub since: Option<i64>,
    /// `since` was checked against the server's clock (the first time the file was reached).
    pub settled: bool,
    /// Opened letters.
    pub seen: BTreeSet<String>,
    pub deleted: BTreeSet<String>,
}

// ---- dates

/// Days since 1970-01-01 of a date in our calendar.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}
/// Year, month, day of unix seconds.
pub(crate) fn civil(secs: i64) -> (i64, usize, i64) {
    let z = secs.div_euclid(DAY) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m as usize, doy - (153 * mp + 2) / 5 + 1)
}
fn stamp(y: i64, m: i64, d: i64, h: i64, min: i64, s: i64) -> Option<i64> {
    let ok = (2000..=9999).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d)
        && (0..24).contains(&h) && (0..60).contains(&min) && (0..=60).contains(&s);
    let at = days(y, m, d) * DAY + h * 3600 + min * 60 + s;
    // (No 31 April.)
    (ok && civil(at - s).2 == d).then_some(at)
}
/// "2027-01-15" (a whole day) or "2027-01-15T18:00:00Z" (seconds may be left out; always UTC).
fn parse_date(text: &str) -> Option<(i64, bool)> {
    let number = |s: &str, n: usize| (s.len() == n && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<i64>().ok()).flatten();
    let (day, time) = match text.split_once('T') { Some((d, t)) => (d, Some(t)), None => (text, None) };
    let p: Vec<&str> = day.split('-').collect();
    let [y, m, d] = p[..] else { return None };
    let (y, m, d) = (number(y, 4)?, number(m, 2)?, number(d, 2)?);
    let Some(time) = time else { return stamp(y, m, d, 0, 0, 0).map(|s| (s, true)) };
    let t: Vec<&str> = time.strip_suffix('Z')?.split(':').collect();
    let (h, min, s) = match t[..] {
        [h, m] => (number(h, 2)?, number(m, 2)?, 0),
        [h, m, s] => (number(h, 2)?, number(m, 2)?, number(s, 2)?),
        _ => return None,
    };
    stamp(y, m, d, h, min, s).map(|s| (s, false))
}
/// An HTTP Date header: "Thu, 31 Dec 2026 05:00:00 GMT".
fn parse_http_date(text: &str) -> Option<i64> {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let p: Vec<&str> = text.split_whitespace().collect();
    let [_, d, m, y, time, "GMT"] = p[..] else { return None };
    let t: Vec<i64> = time.split(':').filter_map(|x| x.parse().ok()).collect();
    let [h, min, s] = t[..] else { return None };
    stamp(y.parse().ok()?, M.iter().position(|x| *x == m)? as i64 + 1, d.parse().ok()?, h, min, s)
}

/// The player's own time zone at that time: seconds to add to UTC.
pub fn zone(at: i64) -> i64 {
    #[cfg(windows)]
    {
        #[repr(C)]
        #[derive(Default)]
        struct SystemTime { year: u16, month: u16, dow: u16, day: u16, hour: u16, minute: u16, second: u16, ms: u16 }
        unsafe extern "system" { fn SystemTimeToTzSpecificLocalTime(zone: *const u8, utc: *const SystemTime, local: *mut SystemTime) -> i32; }
        let ((y, m, d), s) = (civil(at), at.rem_euclid(DAY));
        let utc = SystemTime { year: y as u16, month: m as u16, day: d as u16, hour: (s / 3600) as u16, minute: (s / 60 % 60) as u16, second: (s % 60) as u16, ..Default::default() };
        let mut t = SystemTime::default();
        if unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut t) } == 0 { return 0; }
        days(t.year.into(), t.month.into(), t.day.into()) * DAY + i64::from(t.hour) * 3600 + i64::from(t.minute) * 60 + i64::from(t.second) - at
    }
    #[cfg(unix)]
    {
        #[repr(C)]
        struct Tm { sec: i32, min: i32, hour: i32, mday: i32, mon: i32, year: i32, wday: i32, yday: i32, isdst: i32, gmtoff: i64, zone: *const i8 }
        unsafe extern "C" { fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm; }
        let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
        if unsafe { localtime_r(&at, &mut tm) }.is_null() { 0 } else { tm.gmtoff }
    }
    #[cfg(not(any(windows, unix)))]
    { let _ = at; 0 }
}

/// MailboxLetter.Bind's date, "d MMM yyyy" in the language's culture and the player's own time zone
/// (`zone`: seconds to add to UTC; a letter with only a day keeps that day everywhere). Month names
/// and Thailand's calendar as .NET's cultures have them. INFERRED: Arabic with the usual calendar.
pub fn date_text(letter: &Letter, language: i64, zone: i64) -> String {
    const MONTHS: [(&[i64], &str); 20] = [
        (&[15], "Jan Feb Mrz Apr Mai Jun Jul Aug Sep Okt Nov Dez"),
        (&[14], "janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc."),
        (&[34, 46], "ene. feb. mar. abr. may. jun. jul. ago. sep. oct. nov. dic."),
        (&[21], "gen feb mar apr mag giu lug ago set ott nov dic"),
        (&[43], "jan fev mar abr mai jun jul ago set out nov dez"),
        (&[26], "jan. feb. mar. apr. mai jun. jul. aug. sep. okt. nov. des."),
        (&[35], "jan feb mar apr maj jun jul aug sep okt nov dec"),
        (&[13], "tammik. helmik. maalisk. huhtik. toukok. kesäk. heinäk. elok. syysk. lokak. marrask. jouluk."),
        (&[8], "jan feb mar apr maj jun jul aug sep okt nov dec"),
        (&[9], "jan feb mrt apr mei jun jul aug sep okt nov dec"),
        (&[30], "янв фев мар апр мая июн июл авг сен окт ноя дек"),
        (&[37], "Oca Şub Mar Nis May Haz Tem Ağu Eyl Eki Kas Ara"),
        (&[23], "1월 2월 3월 4월 5월 6월 7월 8월 9월 10월 11월 12월"),
        (&[22], "1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月"),
        (&[40], "1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月"),
        (&[41], "一月 二月 三月 四月 五月 六月 七月 八月 九月 十月 十一月 十二月"),
        (&[27], "sty lut mar kwi maj cze lip sie wrz paź lis gru"),
        (&[36], "ม.ค. ก.พ. มี.ค. เม.ย. พ.ค. มิ.ย. ก.ค. ส.ค. ก.ย. ต.ค. พ.ย. ธ.ค."),
        (&[1], "يناير فبراير مارس أبريل مايو يونيو يوليو أغسطس سبتمبر أكتوبر نوفمبر ديسمبر"),
        (&[10], "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec"),
    ];
    let (y, m, d) = civil(letter.date + if letter.whole_day { 0 } else { zone });
    let names = MONTHS.iter().find(|(ids, _)| ids.contains(&language)).unwrap_or(&MONTHS[19]).1;
    let y = if language == 36 { y + 543 } else { y };
    let text = format!("{d} {} {y}", names.split(' ').nth(m - 1).unwrap_or(""));
    if language == 1 { crate::lang::shape_rtl(&text) } else { text }
}

// ---- the file

/// Plain text: no control characters but line breaks (`lines`), at most `max` characters.
fn plain(v: &serde_json::Value, max: usize, lines: bool) -> String {
    let s: String = v.as_str().unwrap_or("").chars().filter(|c| !c.is_control() || lines && *c == '\n').take(max).collect();
    s.trim().to_owned()
}
/// "Portuguese (Brazil)", "Portuguese_Brazil" and "portuguesebrazil" are one language.
fn language_key(name: &str) -> String {
    name.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase()
}
/// The short names a file may use for the game's languages (lang::LANGUAGES), the usual one first.
const TAGS: [(i64, &[&str]); 21] = [
    (10, &["en"]), (15, &["de"]), (14, &["fr"]), (34, &["es"]), (46, &["es-419", "es", "Spanish"]), (21, &["it"]), (43, &["pt-BR", "pt"]),
    (26, &["no", "nb"]), (35, &["sv"]), (13, &["fi"]), (8, &["da"]), (9, &["nl"]), (30, &["ru"]), (37, &["tr"]), (23, &["ko"]),
    (22, &["ja"]), (40, &["zh-Hans", "zh-CN"]), (41, &["zh-Hant", "zh-TW"]), (27, &["pl"]), (36, &["th"]), (1, &["ar"]),
];
/// A link's address: https, a plain host, nothing a program could read as more than one address.
pub fn link_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    url.len() <= 300 && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
        && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        && url.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&()*+,;=%".contains(&b))
}
/// "1.0" as numbers, trailing zeros aside. None: not a version.
fn version(text: &str) -> Option<Vec<u64>> {
    let mut v = text.trim().split('.').map(|p| p.parse::<u64>().ok()).collect::<Option<Vec<_>>>()?;
    while v.last() == Some(&0) { v.pop(); }
    Some(v)
}
fn words(v: &serde_json::Value, link: &serde_json::Value) -> Words {
    Words { title: plain(&v["title"], 120, false), text: plain(&v["text"], 6000, true), link: plain(link, 40, false) }
}
fn parse_letter(v: &serde_json::Value) -> Option<Letter> {
    let id = letter_id(v)?;
    let kind = match v["kind"].as_str().or(v["kind"].is_null().then_some("generic"))? {
        "generic" => Kind::Generic,
        "patch_notes" => Kind::PatchNotes,
        _ => return None,
    };
    let (date, whole_day) = parse_date(v["date"].as_str()?)?;
    let english = words(v, &v["link"]["text"]);
    if english.title.is_empty() || english.text.is_empty() { return None; }
    // (A letter whose limits can't be read isn't shown to players it may not be meant for.)
    let limit = |key: &str| -> Option<Option<Vec<u64>>> {
        if v[key].is_null() { Some(None) } else { version(v[key].as_str()?).map(Some) }
    };
    let expires = if v["expires"].is_null() { None } else {
        let (at, day) = parse_date(v["expires"].as_str()?)?;
        Some(if day { at + DAY } else { at })
    };
    Some(Letter {
        id, kind, date, whole_day, english, expires,
        translations: v["translations"].as_object().into_iter().flatten().map(|(k, t)| (language_key(k), words(t, &t["link"]))).collect(),
        url: v["link"]["url"].as_str().filter(|u| link_ok(u)).map(str::to_owned),
        min: limit("min_version")?,
        max: limit("max_version")?,
    })
}
fn letter_id(v: &serde_json::Value) -> Option<String> {
    v["id"].as_str().filter(|id| (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))).map(str::to_owned)
}

/// Reads the file; an error only when it isn't a letters file at all. A letter this version can't
/// read (another kind, a broken date) is left out, the rest stay.
pub fn parse(bytes: &[u8]) -> Result<Mail, String> {
    if bytes.len() as u64 > MAX_FILE { return Err("too big".into()); }
    let v: serde_json::Value = serde_json::from_slice(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)).map_err(|e| e.to_string())?;
    let list = v["letters"].as_array().ok_or("no \"letters\" list")?;
    let mut mail = Mail::default();
    for l in list {
        let Some(id) = letter_id(l) else { continue };
        // (The first of an id counts.)
        if !mail.ids.insert(id) || mail.letters.len() >= MAX_LETTERS { continue; }
        mail.letters.extend(parse_letter(l));
    }
    Ok(mail)
}

impl Letter {
    /// Its words in a language, English where that has none.
    pub fn words(&self, language: i64) -> Words {
        let shape = |s: &str| if language == 1 { s.split('\n').map(crate::lang::shape_rtl).collect::<Vec<_>>().join("\n") } else { s.to_owned() };
        let name = crate::lang::by_id(language).map(|l| language_key(l.name));
        let tags = TAGS.iter().find(|t| t.0 == language).map_or(&[][..], |t| t.1);
        let own = name.into_iter().chain(tags.iter().map(|t| language_key(t))).find_map(|k| self.translations.get(&k));
        let pick = |f: fn(&Words) -> &String| own.map(f).filter(|s| !s.is_empty()).map_or_else(|| f(&self.english).clone(), |s| shape(s));
        Words { title: pick(|w| &w.title), text: pick(|w| &w.text), link: pick(|w| &w.link) }
    }
    /// Whether it was written after `since` (a letter with only a day: that whole day).
    fn after(&self, since: i64) -> bool {
        self.date + if self.whole_day { DAY - 1 } else { 0 } > since
    }
    fn shows(&self, app: &[u64], now: i64) -> bool {
        self.min.as_deref().is_none_or(|m| app >= m) && self.max.as_deref().is_none_or(|m| app <= m) && self.expires.is_none_or(|e| now < e)
    }
}

// ---- the player's side

impl State {
    pub fn is_new(&self, l: &Letter) -> bool {
        !self.seen.contains(&l.id) && !self.deleted.contains(&l.id) && self.since.is_some_and(|s| l.after(s))
    }
    fn open(&mut self, id: &str) { self.seen.insert(id.to_owned()); }
    fn delete(&mut self, id: &str) {
        self.open(id);
        self.deleted.insert(id.to_owned());
    }

    /// The first time the file is reached: `since` was the player's own clock. `now` is the server's
    /// time and `ahead` how far the player's clock is ahead of it. A clock that is still as wrong
    /// as at the first start is corrected; one that said an impossible day (before the mailbox, or
    /// a day that hasn't come) tells nothing, so the letters there now are the old ones.
    fn settle(&mut self, mail: &Mail, now: i64, ahead: i64) {
        if self.settled { return; }
        let since = self.since.unwrap_or(now + ahead) - ahead;
        self.since = Some(if (BORN..=now).contains(&since) { since } else { now });
        self.settled = true;
        // (Dated only "today" and already there on the first day: older than the first start, as far
        // as anyone can tell.)
        let since = self.since.unwrap_or(now);
        if now.div_euclid(DAY) == since.div_euclid(DAY) {
            self.seen.extend(mail.letters.iter().filter(|l| l.whole_day && l.date <= since && l.after(since)).map(|l| l.id.clone()));
        }
    }
    /// Forgets letters that are no longer in the file.
    fn clean(&mut self, mail: &Mail) {
        self.seen.retain(|id| mail.ids.contains(id));
        self.deleted.retain(|id| mail.ids.contains(id));
    }
}

/// The letters shown, in the list's order, and whether each is new.
pub fn shown<'a>(mail: &'a Mail, state: &State, app: &str, now: i64) -> Vec<(&'a Letter, bool)> {
    let app = version(app).unwrap_or_default();
    let mut list: Vec<_> = mail.letters.iter().filter(|l| l.shows(&app, now) && !state.deleted.contains(&l.id)).map(|l| (l, state.is_new(l))).collect();
    list.sort_by_key(|(l, new)| (!new, std::cmp::Reverse(l.date)));
    list
}

// ---- the download and its saved copy

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    etag: Option<String>,
    body: String,
}
fn read_saved(root: &Path) -> Option<(Mail, Option<String>)> {
    let s: Saved = serde_json::from_slice(&std::fs::read(root.join(SAVED)).ok()?).ok()?;
    Some((parse(s.body.as_bytes()).ok()?, s.etag))
}

/// What the background check found out.
#[derive(Debug, PartialEq)]
enum Got {
    Saved(Mail),
    /// The file as it is now, and the server's clock.
    Fresh(Mail, Option<i64>),
}
/// The saved letters at once, then one request. Whatever goes wrong there (offline, no file, a
/// broken or too large one) changes nothing: the saved letters stay.
fn check(root: &Path, url: &str, mut tell: impl FnMut(Got)) {
    let saved = read_saved(root);
    if let Some((mail, _)) = &saved { tell(Got::Saved(mail.clone())); }
    let tag = saved.as_ref().and_then(|s| s.1.clone());
    let log = |e: &str| eprintln!("mailbox: {e}");
    let (answer, date) = match rrbtd6_coop::codes::fetch_dated(url, MAX_FILE, tag.as_deref(), TIMEOUT) {
        Ok(a) => a,
        Err(e) => return log(&e),
    };
    let server = date.as_deref().and_then(parse_http_date);
    match (answer.status, saved) {
        (304, Some((mail, _))) => tell(Got::Fresh(mail, server)),
        (200, _) => match parse(&answer.body) {
            Ok(mail) => {
                let copy = Saved { etag: answer.etag, body: String::from_utf8_lossy(&answer.body).into_owned() };
                if let Err(e) = crate::save_file::write_json(&root.join(SAVED), &copy) { log(&format!("the letters couldn't be saved: {e}")); }
                tell(Got::Fresh(mail, server));
            }
            Err(e) => log(&format!("the file can't be read: {e}")),
        },
        (status, _) => log(&format!("the server answered {status}")),
    }
}

#[derive(Default)]
struct Inbox {
    started: bool,
    answers: Option<mpsc::Receiver<Got>>,
    mail: Mail,
    /// How far the player's clock is ahead of the server's (once an answer said so).
    ahead: i64,
    /// Goes up with each change; the screen builds its list again.
    generation: u64,
    /// Whether any letter shown is new, as of (generation, minute).
    pending: Option<(u64, i64, bool)>,
}
impl Inbox {
    fn apply(&mut self, state: &mut State, got: Got, clock: i64) {
        self.generation += 1;
        match got {
            Got::Saved(mail) => self.mail = mail,
            Got::Fresh(mail, server) => {
                if let Some(server) = server { self.ahead = clock - server; }
                state.settle(&mail, clock - self.ahead, self.ahead);
                state.clean(&mail);
                self.mail = mail;
            }
        }
    }
    fn now(&self, clock: i64) -> i64 { clock - self.ahead }
}
static INBOX: Mutex<Option<Inbox>> = Mutex::new(None);
fn inbox<T>(f: impl FnOnce(&mut Inbox) -> T) -> T {
    f(INBOX.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

fn clock() -> i64 { crate::community_mods::now() as i64 }
/// This build's version (min_version / max_version compare with it).
fn app() -> &'static str { include_str!("../../VERSION").trim() }
fn url() -> String {
    // (Test runs read a local file server's letters.)
    std::env::var("RRBTD6_AUTOTEST").ok().and_then(|_| std::env::var("RRBTD6_MAIL_URL").ok())
        .unwrap_or_else(|| format!("{}{FILE}", crate::community_index::BRANCH_URL))
}
/// (Not in tests: the profile is one for the whole process.)
fn change(root: &Path, change: impl FnOnce(&mut State)) {
    if cfg!(test) { return; }
    let mut state = crate::local_profile::get(root).mail;
    let before = state.clone();
    change(&mut state);
    if state != before { let _ = crate::local_profile::update(root, |p| p.mail = state); }
}

/// Every frame of the main menu and the Mailbox: starts the one check of this game start, and takes
/// in what it found. Never waits.
pub fn update(root: &Path) {
    if cfg!(test) { return; }
    let got: Vec<Got> = inbox(|b| {
        if !std::mem::replace(&mut b.started, true) {
            let (tx, rx) = mpsc::channel();
            b.answers = Some(rx);
            let root = root.to_owned();
            let _ = std::thread::Builder::new().name("mailbox".into()).spawn(move || check(&root, &url(), |g| { let _ = tx.send(g); }));
        }
        b.answers.as_ref().map(|a| a.try_iter().collect()).unwrap_or_default()
    });
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| change(root, |s| { s.since.get_or_insert(clock()); }));
    for g in got { change(root, |s| inbox(|b| b.apply(s, g, clock()))); }
}
/// MailboxButton: whether its pip and glow show.
pub fn has_new(root: &Path) -> bool {
    let minute = clock() / 60;
    if let Some(on) = inbox(|b| b.pending.filter(|p| (p.0, p.1) == (b.generation, minute)).map(|p| p.2)) { return on; }
    let state = crate::local_profile::get(root).mail;
    inbox(|b| {
        let on = shown(&b.mail, &state, app(), b.now(clock())).iter().any(|l| l.1);
        b.pending = Some((b.generation, minute, on));
        on
    })
}
/// Goes up whenever the list may have changed.
pub fn generation() -> u64 { inbox(|b| b.generation) }
/// The list as MailboxScreen shows it.
pub fn list(root: &Path) -> Vec<(Letter, bool)> {
    let state = crate::local_profile::get(root).mail;
    inbox(|b| shown(&b.mail, &state, app(), b.now(clock())).into_iter().map(|(l, new)| (l.clone(), new)).collect())
}
/// A letter was opened: it is no longer new.
pub fn opened(root: &Path, id: &str) {
    change(root, |s| s.open(id));
    inbox(|b| b.generation += 1);
}
pub fn delete(root: &Path, id: &str) {
    change(root, |s| s.delete(id));
    inbox(|b| b.generation += 1);
}

#[cfg(test)]
#[path = "mailbox_tests.rs"]
mod tests;
