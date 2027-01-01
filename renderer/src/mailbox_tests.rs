use super::*;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};

fn at(text: &str) -> i64 { parse_date(text).unwrap().0 }
fn mail(letters: serde_json::Value) -> Mail { parse(json!({ "letters": letters }).to_string().as_bytes()).unwrap() }
fn letter(id: &str, date: &str) -> serde_json::Value { json!({"id": id, "date": date, "title": id, "text": "Hello"}) }
fn since(text: &str) -> State { State { since: Some(at(text)), settled: true, ..Default::default() } }
fn ids(mail: &Mail, state: &State, now: &str) -> Vec<(String, bool)> {
    shown(mail, state, "1.0", at(now)).into_iter().map(|(l, n)| (l.id.clone(), n)).collect()
}
fn row(id: &str, new: bool) -> (String, bool) { (id.into(), new) }

#[test]
fn dates_are_read_and_written() {
    assert_eq!(parse_date("1999-12-31"), None);
    assert_eq!(parse_date("2026-12-01"), Some((BORN, true)));
    assert_eq!(parse_date("2026-12-01T01:02:03Z"), Some((BORN + 3723, false)));
    assert_eq!(parse_date("2026-12-01T01:02Z"), Some((BORN + 3720, false)));
    assert!(parse_date("2028-02-29").is_some());
    for bad in ["2027-02-29", "2027-04-31", "2027-13-01", "27-01-01", "2027-1-1", "2027-01-01T25:00Z", "2027-01-01T10:00", "tomorrow", ""] {
        assert_eq!(parse_date(bad), None, "{bad}");
    }
    assert_eq!(parse_http_date("Tue, 01 Dec 2026 01:02:03 GMT"), Some(BORN + 3723));
    assert_eq!(parse_http_date("yesterday"), None);
    for day in 0..40_000 {
        let (y, m, d) = civil(day * DAY + 5);
        assert_eq!(days(y, m as i64, d), day);
    }
    let m = mail(json!([letter("day", "2027-03-05"), letter("time", "2027-03-05T23:30:00Z")]));
    assert_eq!(date_text(&m.letters[0], 10, 3600), "5 Mar 2027", "a day is that day everywhere");
    assert_eq!(date_text(&m.letters[1], 10, 3600), "6 Mar 2027", "a time is in the player's zone");
    assert_eq!(date_text(&m.letters[0], 15, 0), "5 Mrz 2027");
    assert_eq!(date_text(&m.letters[0], 36, 0), "5 มี.ค. 2570");
    assert!(zone(BORN).abs() <= 14 * 3600);
}

#[test]
fn what_the_file_may_hold() {
    let m = mail(json!([
        {"id": "a", "date": "2027-01-01", "title": " One\u{7} ", "text": "x\r\ny", "kind": "patch_notes", "colour": 3, "link": {"text": "Go", "url": "https://example.com/a?b=c"}},
        {"id": "a", "date": "2027-01-02", "title": "Twice", "text": "x"},
        {"id": "gift", "date": "2027-01-01", "title": "x", "text": "x", "kind": "gift"},
        {"id": "no text", "date": "2027-01-01", "title": "x", "text": "x"},
        {"id": "empty", "date": "2027-01-01", "title": "x", "text": " "},
        {"id": "undated", "title": "x", "text": "x"},
        {"id": "limits", "date": "2027-01-01", "title": "x", "text": "x", "min_version": "soon"},
        7,
        {"id": "b", "date": "2027-01-01", "title": "x".repeat(500), "text": "x", "link": {"url": "http://example.com"}}
    ]));
    assert_eq!(m.letters.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    let a = &m.letters[0];
    assert_eq!((a.kind, a.english.title.as_str(), a.english.text.as_str()), (Kind::PatchNotes, "One", "x\ny"));
    assert_eq!(a.url.as_deref(), Some("https://example.com/a?b=c"));
    assert_eq!((m.letters[1].english.title.len(), &m.letters[1].url), (120, &None));
    assert!(m.ids.contains("gift"), "known, though not shown: what was read of it isn't forgotten");
    assert_eq!(parse(b"{\"letters\":[],\"more\":1}").unwrap(), Mail::default());
    for bad in [&b""[..], b"<html>", b"[]", b"{}", b"{\"letters\":{}}", b"{\"letters\":["] { assert!(parse(bad).is_err()); }
    assert!(parse(&vec![b' '; MAX_FILE as usize + 1]).is_err());
}

#[test]
fn links_are_plain_https() {
    for ok in ["https://github.com/a/b", "https://a.b", "https://a.b/x?y=1&z=%20#t"] { assert!(link_ok(ok), "{ok}"); }
    for bad in ["http://a.b", "file:///c:/x", "javascript:alert(1)", "https://", "https://localhost", "https://a.b@evil.com", "https://a.b:80/", "https://a.b/ x",
        "https://a.b/\"&calc", "https://a.b/`x`", "https://а.b", "https://a.b/\n", "HTTPS://a.b", "https://.b", "https://a.b/^x", "https://a.b/x|y"] {
        assert!(!link_ok(bad), "{bad}");
    }
    assert!(!link_ok(&format!("https://a.b/{}", "x".repeat(300))));
}

#[test]
fn versions_and_expiry() {
    let mut l = letter("a", "2027-01-01");
    l["min_version"] = json!("1.0"); l["max_version"] = json!("1.9"); l["expires"] = json!("2027-02-01");
    let m = mail(json!([l]));
    let on = |app: &str, now: &str| !shown(&m, &State::default(), app, at(now)).is_empty();
    assert!(on("1.0.0", "2027-01-05") && on("1.0", "2027-01-05") && on("1.9", "2027-01-05"));
    assert!(!on("0.999", "2027-01-05") && !on("1.10", "2027-01-05"));
    assert!(on("1.0", "2027-02-01T23:59Z") && !on("1.0", "2027-02-02"), "its last day counts");
}

#[test]
fn translations_fall_back_to_english() {
    let mut l = letter("a", "2027-01-01");
    l["link"] = json!({"text": "More", "url": "https://a.b"});
    l["translations"] = json!({"German": {"title": "Hallo", "text": "Welt", "link": "Mehr"}, "es": {"title": "Hola"}, "pt-BR": {"text": "Mundo"}, "Klingon": {"title": "nuqneH"}, "ja": 5});
    let m = mail(json!([l]));
    let w = |id| { let w = m.letters[0].words(id); (w.title, w.text, w.link) };
    let t = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    assert_eq!(w(10), t("a", "Hello", "More"));
    assert_eq!(w(15), t("Hallo", "Welt", "Mehr"));
    assert_eq!(w(34), t("Hola", "Hello", "More"));
    assert_eq!(w(46), t("Hola", "Hello", "More"), "Latin America reads Spanish");
    assert_eq!(w(43), t("a", "Mundo", "More"));
    assert_eq!(w(22), t("a", "Hello", "More"));
    // Every language of the game can be named by its name and by a tag.
    for lang in crate::lang::LANGUAGES.iter().filter(|l| l.table.is_some()) {
        let tag = TAGS.iter().find(|t| t.0 == lang.id).unwrap_or_else(|| panic!("no tag for {}", lang.name)).1[0];
        for name in [lang.name, tag] {
            let mut l = letter("a", "2027-01-01");
            l["translations"] = json!({name: {"title": "123"}});
            if lang.id != 1 { assert_eq!(mail(json!([l])).letters[0].words(lang.id).title, "123", "{name}"); }
        }
    }
}

#[test]
fn new_read_deleted_and_their_order() {
    let m = mail(json!([letter("old", "2027-01-01"), letter("b", "2027-02-02"), letter("c", "2027-02-03"), letter("d", "2027-02-04")]));
    let mut s = since("2027-02-01");
    let now = "2027-03-01";
    assert_eq!(ids(&m, &s, now), [row("d", true), row("c", true), row("b", true), row("old", false)]);
    s.open("d");
    assert_eq!(ids(&m, &s, now), [row("c", true), row("b", true), row("d", false), row("old", false)], "read ones go below");
    s.delete("d");
    assert_eq!(ids(&m, &s, now), [row("c", true), row("b", true), row("old", false)]);
    // The file drops d and gains e: d's marks go, the rest stay.
    s.seen.insert("c".into());
    let next = mail(json!([letter("c", "2027-02-03"), letter("e", "2027-02-05")]));
    s.clean(&next);
    assert_eq!((s.seen.len(), s.deleted.len()), (1, 0));
    assert_eq!(ids(&next, &s, now), [row("e", true), row("c", false)]);
}

/// First start at `clock` (the player's), the file first reached `later` seconds on, at `server`.
fn first(m: &Mail, clock: &str, server: Option<&str>, later: i64) -> State {
    let mut s = State { since: Some(at(clock)), ..Default::default() };
    let mut b = Inbox::default();
    b.apply(&mut s, Got::Fresh(m.clone(), server.map(at)), at(clock) + later);
    s
}
#[test]
fn a_new_player_is_not_greeted_with_old_letters() {
    let m = mail(json!([letter("old", "2027-01-01"), letter("today", "2027-02-01"), letter("hour", "2027-02-01T09:00Z"), letter("next", "2027-02-10")]));
    let new = |s: &State| m.letters.iter().filter(|l| s.is_new(l)).map(|l| l.id.clone()).collect::<Vec<_>>();
    let noon = "2027-02-01T12:00Z";
    // The clock is right.
    assert_eq!(new(&first(&m, noon, Some(noon), 0)), ["next"]);
    // Two hours off is a clock like any other; a year behind or ahead is put right.
    for clock in ["2027-02-01T10:00Z", "2026-02-01T12:00Z", "2028-02-01T12:00Z", "2001-01-01T00:00Z", "2090-01-01T00:00Z"] {
        assert_eq!(new(&first(&m, clock, Some(noon), 0)), ["next"], "{clock}");
    }
    // Offline for two weeks after the first start: what came in between is new.
    assert_eq!(new(&first(&m, noon, Some("2027-02-15T12:00Z"), 14 * DAY)), ["today", "next"]);
    // The same, with a clock a year behind all along.
    assert_eq!(new(&first(&m, "2026-02-01T12:00Z", Some("2027-02-15T12:00Z"), 14 * DAY)), ["today", "next"]);
    // Offline, and the clock put right in between: no telling, so nothing is new.
    let mut s = State { since: Some(at("2001-01-01")), ..Default::default() };
    s.settle(&m, at("2027-02-15"), 0);
    assert!(new(&s).is_empty());
    // A server that doesn't say the time: the player's clock is taken.
    assert_eq!(new(&first(&m, noon, None, 0)), ["next"]);
    // Settled once: a clock changed later moves nothing.
    let mut s = first(&m, noon, Some(noon), 0);
    let before = s.clone();
    Inbox::default().apply(&mut s, Got::Fresh(m.clone(), Some(at("2027-02-20"))), at("2001-01-01"));
    assert_eq!(s, before);
}

#[test]
fn a_wrong_clock_does_not_expire_letters() {
    let mut l = letter("a", "2027-02-10");
    l["expires"] = json!("2027-03-01");
    let mut b = Inbox::default();
    b.apply(&mut since("2027-02-01"), Got::Fresh(mail(json!([l])), Some(at("2027-02-12"))), at("2040-01-01"));
    assert_eq!(b.now(at("2040-01-01")), at("2027-02-12"));
}

#[test]
fn the_profile_keeps_it() {
    // A profile from before the mailbox: no first start noted, nothing read.
    let mut p: crate::local_profile::Profile = serde_json::from_value(json!({"name": "Someone"})).unwrap();
    assert_eq!(p.mail, State::default());
    p.mail.since = Some(5);
    p.mail.open("a");
    p.mail.delete("b");
    let back: crate::local_profile::Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(back.mail, p.mail);
    assert_eq!((back.mail.seen.len(), back.mail.deleted.iter().map(String::as_str).collect::<Vec<_>>()), (2, vec!["b"]));
}

/// A file server: one answer per request, and each request as it came.
fn serve(answers: Vec<Vec<u8>>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}/{FILE}", l.local_addr().unwrap().port());
    (url, std::thread::spawn(move || answers.into_iter().map(|a| {
        let (mut c, _) = l.accept().unwrap();
        let mut asked = String::new();
        for line in BufReader::new(c.try_clone().unwrap()).lines() {
            let line = line.unwrap();
            if line.is_empty() { break; }
            asked += &(line.to_ascii_lowercase() + "\n");
        }
        let _ = c.write_all(&a);
        asked
    }).collect()))
}
fn answer(status: &str, date: &str, body: &str) -> Vec<u8> {
    format!("HTTP/1.1 {status}\r\nDate: {date}\r\nETag: \"v1\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).into_bytes()
}

#[test]
fn from_a_file_server() {
    let dir = std::env::temp_dir().join(format!("rrbtd6-mail-server-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = |l: serde_json::Value| json!({"version": 1, "letters": l}).to_string();
    let one = file(json!([letter("old", "2027-01-01")]));
    let two = file(json!([letter("old", "2027-01-01"), letter("news", "2027-02-10")]));
    let (feb1, feb12) = ("Mon, 01 Feb 2027 12:00:00 GMT", "Fri, 12 Feb 2027 12:00:00 GMT");
    let big = answer("200 OK", feb12, &" ".repeat(MAX_FILE as usize + 10));
    let (url, asked) = serve(vec![
        answer("404 Not Found", feb1, "no"), answer("200 OK", feb1, &one), answer("304 Not Modified", feb1, ""), answer("200 OK", feb12, &two),
        answer("200 OK", feb12, "{\"letters\": oops"), big, answer("500 Oh No", feb12, ""), answer("302 Found", feb12, ""),
    ]);
    // One game start: its letters, and what the player has of them.
    let mut state = State { since: Some(at("2027-02-01T11:00Z")), ..Default::default() };
    let mut start = |url: &str, clock: &str| {
        let mut b = Inbox::default();
        check(&dir, url, |g| b.apply(&mut state, g, at(clock)));
        (ids(&b.mail, &state, clock), state.settled)
    };
    assert_eq!(start(&url, "2027-02-01T12:00Z"), (vec![], false), "no file yet: an empty mailbox");
    assert_eq!(start(&url, "2027-02-01T12:00Z"), (vec![row("old", false)], true), "an old letter counts as read");
    assert_eq!(start(&url, "2027-02-01T12:00Z").0, [row("old", false)], "unchanged");
    let now = "2027-02-12T12:00Z";
    let both = [row("news", true), row("old", false)];
    assert_eq!(start(&url, now).0, both);
    for what in ["broken", "too large", "server error", "moved"] { assert_eq!(start(&url, now).0, both, "{what}: the saved letters stay"); }
    let asked = asked.join().unwrap();
    assert_eq!(start(&url, now).0, both, "offline");
    // A damaged saved copy is no copy, and brings no ETag along.
    std::fs::write(dir.join(SAVED), b"{\"etag\":\"\\\"v1\\\"\",\"body\":\"nonsense\"}").unwrap();
    assert_eq!(start(&url, now).0, []);
    let (url, last) = serve(vec![answer("200 OK", feb12, &two)]);
    assert_eq!(start(&url, now).0, both);
    assert!(!last.join().unwrap()[0].contains("if-none-match"));
    assert!(!asked[1].contains("if-none-match") && asked[2].contains("if-none-match: \"v1\""));
    // Nothing about the player goes along.
    for a in &asked {
        for line in a.lines() {
            let name = line.split(':').next().unwrap();
            assert!(line.starts_with("get /mailbox/mail.json http/1.1") || ["host", "user-agent", "accept", "accept-encoding", "if-none-match"].contains(&name), "{line}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
