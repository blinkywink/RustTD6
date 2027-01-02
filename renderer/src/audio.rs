//! Sound effects and music from local_extracted/audio (tools/assets/export_audio.py).
//!
//! - Which sounds start, how far apart: game/sounds.rs. Here the groups (AudioFactory, VERIFIED-DECOMP 58.2 ExecuteTask @0x181897e00,
//!   FindFreeSource @0x181882250): in a full one the sound that has played longest stops for the new one; 200 sounds in all.
//! - Music: the menus play the title theme (AudioJukeBox.GetTitleTheme). A game plays the
//!   jukebox playlist (savedPlayList) when the Settings jukebox tick (useJukeBox) is on and it
//!   has tracks, else its map's MapDetails.mapMusic as a one-track list, looping
//!   (InGameMusicFactory.SetUsePlayList / PopulateList). The jukebox screen picks what plays
//!   while it is open.

use crate::game::Sfx;
use quad_snd::{AudioContext, PlaySoundParams};
use std::rc::Rc;
use std::collections::HashMap;
use std::path::PathBuf;

/// Fallback when ui/runtime/jukebox.json (export_jukebox.py) is missing.
const FALLBACK_PLAYLIST: [&str; 6] = ["MusicUpbeat1A", "MusicUpbeat2A", "MusicUpbeat3A", "MusicCityA", "MusicBTD5JazzA", "MusicSailsAgain"];

/// The jukebox's tracks (AudioJukeBox.musicTrackData, in its order): the ones listed in the
/// jukebox (not unavailableInJukeBox). Account ownership is applied when its cached
/// snapshot arrives; startup initially offers free tracks. (clip id, localized name key)
fn playlist(root: &std::path::Path) -> Vec<(String, String)> {
    crate::frontend::jukebox::saved_playlist(root,&Default::default()).unwrap_or_else(||FALLBACK_PLAYLIST.iter().map(|s|(s.to_string(),String::new())).collect())
}

#[cfg(test)]
mod storage_tests {
    use super::*;

    #[test]
    fn flac_duration_and_invalid_headers() {
        let mut header=vec![0;42];
        header[..4].copy_from_slice(b"fLaC");
        header[4]=0x80;header[7]=34;
        let bits=(48000u64<<44)|(1<<41)|(15<<36)|96000;
        header[18..26].copy_from_slice(&bits.to_be_bytes());
        assert_eq!(audio_secs(&header),2.0);
        for n in 0..42{assert_eq!(audio_secs(&header[..n]),0.0);}
        header[7]=33;assert_eq!(audio_secs(&header),0.0);
        assert!(quad_snd::decode_samples(b"invalid audio").is_err());
    }

    /// RRBTD6_MP3=<file>: the jukebox's MP3 decoder gives stereo 44.1 kHz samples.
    #[test]
    #[ignore]
    fn custom_mp3_decodes() {
        let path=PathBuf::from(std::env::var("RRBTD6_MP3").expect("set RRBTD6_MP3 to an MP3 file"));
        let p=Prepared::read_custom(&path).expect("decodes");
        assert!(p.samples.len().is_multiple_of(2)&&p.secs>0.5,"{} samples",p.samples.len());
        assert!(p.samples.iter().any(|s|s.abs()>0.01));
        eprintln!("{}: {:.2} s",path.display(),p.secs);
    }

    // Generate synthetic pairs with tools/test_audio_storage.py, or use local
    // WAV+FLAC pairs. No proprietary audio is included in the repository.
    #[test]
    #[ignore]
    fn lossless_mixer_equivalence() {
        let root=PathBuf::from(std::env::var("RRBTD6_AUDIO_FIXTURES").expect("set RRBTD6_AUDIO_FIXTURES to WAV+FLAC fixture directory"));
        let root=if root.is_relative(){PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(root)}else{root};
        let mut count=0;
        for file in std::fs::read_dir(root).unwrap(){
            let p=file.unwrap().path();
            if p.extension().and_then(|s|s.to_str())!=Some("wav"){continue;}
            let wav=std::fs::read(&p).unwrap();
            let flac=std::fs::read(p.with_extension("flac")).unwrap();
            assert_eq!(audio_secs(&wav),audio_secs(&flac),"duration: {}",p.display());
            let start=std::time::Instant::now();
            let a=quad_snd::decode_samples(&wav).unwrap();let wav_ms=start.elapsed().as_secs_f64()*1000.0;
            let start=std::time::Instant::now();
            let b=quad_snd::decode_samples(&flac).unwrap();let flac_ms=start.elapsed().as_secs_f64()*1000.0;
            assert_eq!(a.len(),b.len());
            assert!(a.iter().zip(&b).all(|(a,b)|a.to_bits()==b.to_bits()),"mixer samples: {}",p.display());
            eprintln!("{}: {} -> {} bytes; decode {:.2} -> {:.2} ms; {} exact mixer samples",p.display(),wav.len(),flac.len(),wav_ms,flac_ms,a.len());
            count+=1;
        }
        assert!(count>=4,"include mono, stereo, 48kHz and 22.05kHz fixtures");
    }
}

#[cfg(test)]
mod vorbis_tests {
    use super::*;

    /// RRBTD6_OGG_FIXTURES=<dir> of <clip>.ogg (export_audio.py) + <clip>.flac (FMOD's decode,
    /// older setups): same duration and mixer length, and how far the two decoders differ.
    #[test]
    #[ignore]
    fn vorbis_matches_fmod_decode() {
        let root=PathBuf::from(std::env::var("RRBTD6_OGG_FIXTURES").expect("set RRBTD6_OGG_FIXTURES to an OGG+FLAC fixture directory"));
        let mut count=0;
        for file in std::fs::read_dir(root).unwrap(){
            let p=file.unwrap().path();
            if p.extension().and_then(|s|s.to_str())!=Some("ogg"){continue;}
            let ogg=std::fs::read(&p).unwrap();
            let flac=std::fs::read(p.with_extension("flac")).unwrap();
            assert!((audio_secs(&ogg)-audio_secs(&flac)).abs()<1e-9,"duration {}: {} vs {}",p.display(),audio_secs(&ogg),audio_secs(&flac));
            let start=std::time::Instant::now();
            let a=quad_snd::decode_samples(&ogg).unwrap();let ogg_ms=start.elapsed().as_secs_f64()*1000.0;
            let b=quad_snd::decode_samples(&flac).unwrap();
            assert_eq!(a.len(),b.len(),"mixer samples: {}",p.display());
            let worst=a.iter().zip(&b).map(|(a,b)|(a-b).abs()).fold(0f32,f32::max);
            eprintln!("{}: {} -> {} bytes, {:.3} s, decode {:.2} ms, largest difference {:.6} ({:.1} dB)",
                      p.display(),flac.len(),ogg.len(),audio_secs(&ogg),ogg_ms,worst,20.0*worst.max(1e-9).log10());
            assert!(worst<2e-3,"{}: decoders differ by {worst}",p.display());
            count+=1;
        }
        assert!(count>0);
    }
}

pub const TOTAL_LIMIT: usize = 200;

/// The sounds looping while their thing lasts (a turning area): which should, as the match last said, and which do.
#[derive(Default)]
struct Loops {
    /// (map key, ids, its sim step, when that step was first seen).
    said: (String, Vec<i64>, u64, f64),
    playing: Vec<(i64, quad_snd::Playback)>,
}

/// A loop goes quiet this long after the match stops stepping (a pause, its end, a menu).
const LOOP_STALL: f64 = 0.15;

/// What `said` means for the sounds: (ids to loop now, ids whose stop clip plays). A stop is heard only when the thing itself
/// ended as the match stepped on: not on a pause, a new match or another map.
fn loop_changes(said: &(String, Vec<i64>, u64, f64), map: &str, ids: &[i64], step: u64) -> Vec<i64> {
    if said.0 != map || step <= said.2 {
        return Vec::new();
    }
    said.1.iter().copied().filter(|i| !ids.contains(i)).collect()
}

/// Clip and its length in seconds.
struct Clip {
    sound: Sound,
    secs: f64,
    /// Its decoded samples' bytes.
    bytes: usize,
}

/// Volumes at slider 100%.
pub const DEFAULT_SFX: f32 = 0.6;
pub const DEFAULT_MUSIC: f32 = 0.4;

pub struct Audio {
    dir: PathBuf,
    context: Rc<AudioContext>,
    jobs: HashMap<String,Job>,
    prepared_music: Option<(String,Prepared)>,
    failed_music: std::collections::HashSet<String>,
    clips: HashMap<String, Option<Clip>>,
    /// The sounds playing by group, the oldest first: when each ends, and its handle.
    playing: HashMap<u64, Vec<(f64, quad_snd::Playback)>>,
    /// The map's sounds playing, by clip.
    playing_alone: HashMap<String, (f64, quad_snd::Playback)>,
    all: Vec<f64>,
    music: Option<(usize, Clip, f64)>,
    loops: Loops,
    playlist: Vec<(String, String)>,
    music_enabled:bool,
    music_account:Option<(bool,u64)>,
    /// BG_MUTED as the music's volume last applied it.
    muted_seen:bool,
    requested_track:Option<usize>,
    /// The jukebox's saved playlist (owned tracks).
    jukebox:Vec<(String,String)>,
    pub sfx_volume: f32,
    /// The Hero Voice slider's, for the heroes' lines.
    pub voice_volume: f32,
    pub music_volume: f32,
    /// Jukebox: repeat the current track / pick the next track at random.
    pub loop_track: bool,
    pub shuffle: bool,
    /// InGameMusicFactory.ShuffledTrackItemDataList: the playlist's indices in the shuffled order.
    order: Vec<usize>,
    /// Delayed sounds and when each is due.
    later: Vec<(f64, Sfx)>,
    /// Requested track change (+1 next, -1 previous), applied on the next `music` call.
    skip: i32,
    /// In-game music state (InGameMusicFactory): the map switch accepted (SwitchNewMusicTrack's
    /// track), the last switch seen, the boss track while BossMusicIsPlaying, and whether the
    /// list plays through (usePlayList) or its track repeats.
    switched:Option<String>,
    seen_switch:Option<String>,
    boss:Option<String>,
    play_through:bool,
    /// Loc keys by track id (ui/runtime/jukebox.json), for tracks that aren't the place's own.
    locs:HashMap<String,String>,
}

// Retain the same quad-snd mixer and resampler. The guard replaces macroquad's
// equivalent guard so prepared PCM can enter the mixer without decoding again.
struct Sound { native:quad_snd::Sound, context:Rc<AudioContext> }
impl Drop for Sound {fn drop(&mut self){self.native.delete(&self.context);}}
fn play_sound(sound:&Sound,params:PlaySoundParams)->quad_snd::Playback{sound.native.play(&sound.context,params)}
fn stop_sound(sound:&Sound){sound.native.stop(&sound.context);}
fn set_sound_volume(sound:&Sound,volume:f32){sound.native.set_volume(&sound.context,volume);}

struct Prepared {samples:std::sync::Arc<[f32]>,secs:f64}
struct Job {music:bool,handle:std::thread::JoinHandle<Option<Prepared>>}
impl Prepared {
    fn read(dir:&std::path::Path,name:&str)->Option<Self>{
        if let Some(file)=name.strip_prefix(crate::frontend::jukebox::CUSTOM){
            return Self::read_custom(&crate::frontend::jukebox::custom_dir(dir.parent().unwrap_or(dir)).join(file));
        }
        // A fresh WAV export overrides compressed data; the game's own Vorbis (export_audio.py)
        // overrides FLAC decoded by older setups.
        let mut bytes=None;
        for ext in ["wav","ogg","flac"]{
            match std::fs::read(dir.join(format!("{name}.{ext}"))){
                Ok(b)=>{bytes=Some(b);break;}
                Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{}
                Err(_)=>return None,
            }
        }
        let bytes=bytes?;
        let secs=audio_secs(&bytes);
        let samples=quad_snd::decode_samples(&bytes).ok()?;
        Some(Self{samples:samples.into(),secs})
    }

    /// A file from the jukebox's custom music folder: MP3 through symphonia, the rest through
    /// quad-snd; the mixer's interleaved stereo at 44.1 kHz either way.
    fn read_custom(path:&std::path::Path)->Option<Self>{
        let bytes=std::fs::read(path).ok()?;
        let mp3=path.extension().and_then(|x|x.to_str()).is_some_and(|x|x.eq_ignore_ascii_case("mp3"));
        let samples=if mp3{decode_mp3(bytes)?}else{quad_snd::decode_samples(&bytes).ok()?};
        let secs=samples.len() as f64/2.0/44100.0;
        Some(Self{samples:samples.into(),secs})
    }
}

/// An MP3's samples as the mixer takes them (interleaved stereo, 44.1 kHz; mono doubled, other
/// rates resampled nearest-neighbour as quad-snd does).
fn decode_mp3(bytes:Vec<u8>)->Option<Vec<f32>>{
    use symphonia::core::{audio::SampleBuffer,codecs::DecoderOptions,formats::FormatOptions,io::MediaSourceStream,meta::MetadataOptions,probe::Hint};
    let mss=MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)),Default::default());
    let mut hint=Hint::new();hint.with_extension("mp3");
    let probed=symphonia::default::get_probe().format(&hint,mss,&FormatOptions::default(),&MetadataOptions::default()).ok()?;
    let mut format=probed.format;
    let track=format.default_track()?.clone();
    let mut decoder=symphonia::default::get_codecs().make(&track.codec_params,&DecoderOptions::default()).ok()?;
    let mut rate=track.codec_params.sample_rate.unwrap_or(44100);
    let mut out:Vec<f32>=Vec::new();
    while let Ok(packet)=format.next_packet(){
        if packet.track_id()!=track.id{continue;}
        let Ok(decoded)=decoder.decode(&packet) else{continue};
        let spec=*decoded.spec();rate=spec.rate;
        let mut buf=SampleBuffer::<f32>::new(decoded.capacity() as u64,spec);
        buf.copy_interleaved_ref(decoded);
        match spec.channels.count(){
            1=>for &s in buf.samples(){out.extend_from_slice(&[s,s]);},
            n if n>=2=>for f in buf.samples().chunks_exact(n){out.extend_from_slice(&f[..2]);},
            _=>{}
        }
    }
    if out.is_empty(){return None;}
    if rate!=44100{
        let frames=out.len()/2;
        let new_frames=(frames as f64*44100.0/rate as f64) as usize;
        out=(0..new_frames).flat_map(|n|{let i=2*((n as f64/new_frames as f64*frames as f64) as usize);[out[i],out[i+1]]}).collect();
    }
    Some(out)
}

fn audio_secs(bytes:&[u8])->f64{
    if bytes.starts_with(b"RIFF"){return wav_secs(bytes);}
    if bytes.starts_with(b"OggS"){return ogg_secs(bytes);}
    // FLAC STREAMINFO: 20-bit rate, 3-bit channels, 5-bit depth, 36-bit samples.
    if bytes.len()<42 || &bytes[..4]!=b"fLaC" || bytes[4]&0x7f!=0 || bytes[5..8]!=[0,0,34]{return 0.0;}
    let bits=u64::from_be_bytes(bytes[18..26].try_into().unwrap());
    let rate=bits>>44;let samples=bits&0x0f_ffff_ffff;
    if rate==0{0.0}else{samples as f64/rate as f64}
}

/// Seconds of an Ogg Vorbis file: the last page's granule position (its sample count) over
/// the identification header's rate.
fn ogg_secs(b:&[u8])->f64{
    // The identification packet starts the first page: 27-byte header, its lacing, then packet.
    if b.len()<28{return 0.0;}
    let first=28+b[26] as usize-1;
    if b.len()<first+16 || &b[first..first+7]!=b"\x01vorbis"{return 0.0;}
    let rate=u32::from_le_bytes(b[first+12..first+16].try_into().unwrap());
    let Some(last)=b.windows(4).rposition(|w|w==b"OggS") else{return 0.0};
    if b.len()<last+14 || rate==0{return 0.0;}
    let granule=i64::from_le_bytes(b[last+6..last+14].try_into().unwrap());
    if granule<0{0.0}else{granule as f64/rate as f64}
}

/// Seconds of 16-bit PCM in a WAV file.
fn wav_secs(b: &[u8]) -> f64 {
    let u16_at = |o: usize| b.get(o..o + 2).map_or(0, |s| u16::from_le_bytes([s[0], s[1]]) as u32);
    let u32_at = |o: usize| b.get(o..o + 4).map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]));
    let (mut o, mut rate, mut frame) = (12, 0, 0);
    while o + 8 <= b.len() {
        let len = u32_at(o + 4) as usize;
        match &b[o..o + 4] {
            b"fmt " => {
                rate = u32_at(o + 12);
                frame = u16_at(o + 20);
            }
            b"data" if rate > 0 && frame > 0 => return len as f64 / (rate * frame) as f64,
            _ => {}
        }
        o += 8 + len + (len & 1);
    }
    0.0
}

/// The clock a delayed clip waits on: Unity's scaled time. AudioFactory's step is Time.timeSinceLevelLoad's
/// (@0x1818839f0, into UpdateDelayedTasks @0x1818835e0), and TimeManager.Update (@0x180d07760) sets Time.timeScale
/// to 3 in fast forward and 0 in a pause.
static SOUND_CLOCK: std::sync::Mutex<(f64, f64, Option<std::time::Instant>)> = std::sync::Mutex::new((0.0, 1.0, None));

fn sound_clock() -> f64 {
    let mut c = SOUND_CLOCK.lock().unwrap();
    let now = std::time::Instant::now();
    c.0 += c.2.map_or(0.0, |l| (now - l).as_secs_f64().min(0.25)) * c.1;
    c.2 = Some(now);
    c.0
}

/// The time scale from now on: 1, the game speed in a match, 0 while it is paused.
pub fn set_sound_speed(scale: f32) {
    sound_clock();
    SOUND_CLOCK.lock().unwrap().1 = scale as f64;
}

/// audio/map_sounds.json (export_audio.py): "<map key>/<removeable id>" -> [[clip, delay s], ...], the
/// map scene's PlaySoundOnRemoveableSold clips.
static MAP_SOUNDS: std::sync::OnceLock<std::collections::HashMap<String, Vec<(String, f32)>>> = std::sync::OnceLock::new();

/// Queues a sold removeable's sounds (PlayInteractableAudio: each clip `delay` s after the sale, at
/// the SFX volume; `faster` as `queue_map_played`'s).
pub fn queue_removeable_sold(map_key: &str, removeable: i64, faster: f32) {
    queue_map_played(map_key, &removeable.to_string(), false, faster);
}

/// ... and as a removal over some rounds begins (Three Mines Around's ore).
pub fn queue_removeable_started(map_key: &str, removeable: i64, faster: f32) {
    queue_map_played(map_key, &format!("{removeable}/start"), false, faster);
}

/// A tapped prop's or an event's sounds: "<map key>/<id>", one at random of its "/any" list with `any`, their delays
/// divided by `faster` (PlayInteractableAudio.PlayAudioTrack: fast-forward's speed / 2, VERIFIED-DECOMP 58.2 @0x1805257c0).
pub fn queue_map_played(map_key: &str, id: &str, any: bool, faster: f32) {
    let key = format!("{map_key}/{id}{}", if any { "/any" } else { "" });
    let Some(list) = MAP_SOUNDS.get().and_then(|m| m.get(&key)) else { return };
    let one = if any { macroquad::rand::gen_range(0, list.len().max(1) as i32) as usize } else { 0 };
    for (clip, delay) in list.iter().skip(one).take(if any { 1 } else { list.len() }) {
        let due = sound_clock() + (if any { *delay } else { delay / faster }).max(0.0) as f64;
        UI_QUEUE.lock().unwrap().push(UiSound { name: clip.clone(), volume: 1.0, due, alone: true, voice: false });
    }
}

impl Audio {
    pub fn new(root: &std::path::Path) -> Self {
        crate::ui_sound::init(root);
        let _ = MAP_SOUNDS.set(std::fs::read(root.join("audio/map_sounds.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default());
        Self {
            dir: root.join("audio"),
            context: Rc::new(AudioContext::new()),
            jobs: HashMap::new(),
            prepared_music: None,
            failed_music: Default::default(),
            clips: HashMap::new(),
            playing: HashMap::new(),
            playing_alone: HashMap::new(),
            all: Vec::new(),
            music: None,
            loops: Default::default(),
            playlist: Vec::new(),music_enabled:true,music_account:None,muted_seen:false,requested_track:None,
            jukebox: playlist(root),
            sfx_volume: DEFAULT_SFX,
            voice_volume: DEFAULT_SFX,
            music_volume: DEFAULT_MUSIC,
            loop_track: crate::frontend::jukebox::play_flags(root).0,
            shuffle: crate::frontend::jukebox::play_flags(root).1,
            order: Vec::new(),
            later: Vec::new(),
            skip: 0,
            switched:None,seen_switch:None,boss:None,play_through:false,
            locs:std::fs::read(root.join("ui/runtime/jukebox.json")).ok().and_then(|b|serde_json::from_slice::<Vec<serde_json::Value>>(&b).ok())
                .unwrap_or_default().iter().filter_map(|t|Some((t["id"].as_str()?.to_owned(),t["loc"].as_str().unwrap_or("").to_owned()))).collect(),
        }
    }

    fn install(&self,prepared:Prepared)->Clip{
        let bytes=prepared.samples.len()*4;
        let native=quad_snd::Sound::from_samples(&self.context,prepared.samples);
        Clip{sound:Sound{native,context:self.context.clone()},secs:prepared.secs,bytes}
    }

    /// Bytes of decoded samples held (effects, the music playing and the next track), for the memory report.
    pub fn sample_bytes(&self)->usize{
        self.clips.values().flatten().map(|c|c.bytes).sum::<usize>()+self.music.as_ref().map_or(0,|m|m.1.bytes)
            +self.prepared_music.as_ref().map_or(0,|p|p.1.samples.len()*4)
    }

    fn request(&mut self,name:&str,music:bool){
        if (music&&self.failed_music.contains(name))||self.jobs.contains_key(name)||self.jobs.len()>=2||(!music&&self.clips.contains_key(name))
            ||(music&&self.prepared_music.as_ref().is_some_and(|(n,_)|n==name)){return;}
        let dir=self.dir.clone();let id=name.to_owned();
        self.jobs.insert(name.to_owned(),Job{music,handle:std::thread::spawn(move||Prepared::read(&dir,&id))});
    }

    fn pump(&mut self){
        let finished:Vec<_>=self.jobs.iter().filter(|(_,j)|j.handle.is_finished()).map(|(n,_)|n.clone()).collect();
        for name in finished{
            let job=self.jobs.remove(&name).unwrap();
            let prepared=job.handle.join().ok().flatten();
            if job.music{
                if let Some(prepared)=prepared{if self.music_enabled{self.prepared_music=Some((name,prepared));}}else{self.failed_music.insert(name);}
            }else{let clip=prepared.map(|p|self.install(p));self.clips.insert(name,clip);}
        }
    }

    fn load_effect(&mut self,name:&str)->Option<Clip>{
        // Preserve first-use event timing. An unprepared effect can still wait;
        // queued burst effects decode concurrently, and music never waits here.
        let prepared=if let Some(job)=self.jobs.remove(name){job.handle.join().ok().flatten()}
            else{Prepared::read(&self.dir,name)};
        prepared.map(|p|self.install(p))
    }

    /// Plays the queued sounds. `now`: seconds of real time.
    pub fn play(&mut self, sfx: &mut Vec<Sfx>, now: f64) {
        self.pump();
        let (effects, hero) = (self.sfx_volume, self.voice_volume);
        for s in sfx.iter().filter(|s| !s.name.is_empty() && volume_of(s.voice, effects, hero) > 0.0) { self.request(&s.name, false); }
        self.all.retain(|&e| e > now);
        // (Sounds with a delay wait here; the due ones join this frame's.)
        let clock = sound_clock();
        for s in std::mem::take(&mut self.later) {
            if s.0 <= clock { sfx.push(Sfx { delay: 0.0, ..s.1 }); } else { self.later.push(s); }
        }
        for s in sfx.drain(..) {
            if s.delay > 0.0 {
                if self.later.len() < TOTAL_LIMIT { self.later.push((clock + s.delay as f64, s)); }
                continue;
            }
            if s.name.is_empty() {
                // (Stops its group: `Game::stop_group`.)
                for (end, sound) in self.playing.remove(&s.group).into_iter().flatten().filter(|x| x.0 > now) {
                    sound.stop(&self.context);
                    if let Some(i) = self.all.iter().position(|&e| e == end) { self.all.swap_remove(i); }
                }
                continue;
            }
            crate::drive::sound(&s.name);
            let volume = s.volume * volume_of(s.voice, self.sfx_volume, self.voice_volume);
            if volume <= 0.0 {
                continue;
            }
            if !self.clips.contains_key(&s.name){
                let clip=self.load_effect(&s.name);self.clips.insert(s.name.clone(),clip);
            }
            let Some(clip)=self.clips.get(&s.name).and_then(|c|c.as_ref()) else{continue};
            let group = self.playing.entry(s.group).or_default();
            group.retain(|x| x.0 > now);
            while s.limit > 0 && group.len() >= s.limit as usize {
                let (end, sound) = group.remove(0);
                sound.stop(&self.context);
                if let Some(i) = self.all.iter().position(|&e| e == end) { self.all.swap_remove(i); }
            }
            if self.all.len() >= TOTAL_LIMIT { continue; }
            let sound = play_sound(&clip.sound, PlaySoundParams { looped: false, volume: volume * gain() });
            let end = now + clip.secs.max(0.05);
            group.push((end, sound));
            self.all.push(end);
        }
    }

    /// A UI clip (clicks: ui_sound.rs) at `volume` times its slider's (the hero slider's for a `voice`), within the
    /// overall limit. An `alone` clip stops the one before it, at no volume too.
    fn play_ui(&mut self, name: &str, volume: f32, alone: bool, voice: bool, now: f64) {
        self.all.retain(|&e| e > now);
        if alone && let Some((end, sound)) = self.playing_alone.remove(name).filter(|x| x.0 > now) {
            sound.stop(&self.context);
            if let Some(i) = self.all.iter().position(|&e| e == end) { self.all.swap_remove(i); }
        }
        let volume = volume * volume_of(voice, self.sfx_volume, self.voice_volume);
        if volume <= 0.0 || self.all.len() >= TOTAL_LIMIT { return; }
        if !self.clips.contains_key(name) {
            let clip = self.load_effect(name);
            self.clips.insert(name.to_owned(), clip);
        }
        let Some(clip) = self.clips.get(name).and_then(|c| c.as_ref()) else { return };
        let sound = play_sound(&clip.sound, PlaySoundParams { looped: false, volume: volume * gain() });
        let end = now + clip.secs.max(0.05);
        self.all.push(end);
        if alone { self.playing_alone.insert(name.to_owned(), (end, sound)); }
    }

    /// Each frame of a match: the ids whose loop should be heard ("<map>/<id>/loop" and "/stop" of map_sounds.json).
    pub fn set_loops(&mut self, map: &str, ids: &[i64], step: u64, over: bool, now: f64) {
        for id in loop_changes(&self.loops.said, map, ids, step) {
            queue_map_played(map, &format!("{id}/stop"), false, 1.0);
        }
        let at = if step == self.loops.said.2 && map == self.loops.said.0 { self.loops.said.3 } else { now };
        self.loops.said = (map.to_owned(), if over { Vec::new() } else { ids.to_vec() }, step, at);
    }

    /// Starts and stops the looping clips as `set_loops` last said (from `music`, which runs on every screen).
    fn run_loops(&mut self, now: f64) {
        let live = now - self.loops.said.3 < LOOP_STALL && self.sfx_volume > 0.0;
        let want: &[i64] = if live { &self.loops.said.1 } else { &[] };
        let want = want.to_vec();
        for (id, sound) in std::mem::take(&mut self.loops.playing) {
            if want.contains(&id) {
                self.loops.playing.push((id, sound));
            } else {
                sound.stop(&self.context);
            }
        }
        for id in want {
            if self.loops.playing.iter().any(|x| x.0 == id) {
                continue;
            }
            let key = format!("{}/{id}/loop", self.loops.said.0);
            let Some(name) = MAP_SOUNDS.get().and_then(|m| m.get(&key)).and_then(|l| l.first()).map(|c| c.0.clone()) else { continue };
            if !self.clips.contains_key(&name) {
                let clip = self.load_effect(&name);
                self.clips.insert(name.clone(), clip);
            }
            let Some(clip) = self.clips.get(&name).and_then(|c| c.as_ref()) else { continue };
            let sound = play_sound(&clip.sound, PlaySoundParams { looped: true, volume: self.sfx_volume * gain() });
            self.loops.playing.push((id, sound));
        }
    }

    /// Keeps the playlist going: the next track starts when the current one ends. Also plays the
    /// menus' queued sounds (`queue_ui`), on the home screen as in a game.
    pub fn music(&mut self, now: f64) {
        if self.muted_seen != BG_MUTED.load(std::sync::atomic::Ordering::Relaxed) {
            self.muted_seen = !self.muted_seen;
            self.set_music_volume(self.music_volume);
        }
        self.run_loops(now);
        let ui = due_ui(&mut UI_QUEUE.lock().unwrap(), sound_clock());
        for s in &ui { crate::drive::sound(&s.0); }
        for (name, volume, alone, voice) in ui {
            self.play_ui(&name, volume, alone, voice, now);
        }
        // The account reader is asynchronous. Refresh once per new snapshot, without
        // polling files or cloning the inventory on ordinary frames.
        if let Some((owned,revision))=crate::frontend::account_preview::music_ownership(self.music_account){
            self.music_account=Some(revision);
            if let Some(tracks)=crate::frontend::jukebox::saved_playlist(self.dir.parent().unwrap_or(&self.dir),&owned){
                self.jukebox=tracks;
            }
        }
        self.pump();
        // For the jukebox screen: what plays and how far through it is.
        let progress=self.music.as_ref().and_then(|(i,c,end)|Some((self.playlist.get(*i)?.0.as_str(),((c.secs-(end-now))/c.secs.max(1e-3)).clamp(0.0,1.0) as f32)));
        crate::frontend::jukebox::publish(progress);
        // (Volume 0 keeps the track playing silently, as in BTD6: raising it again doesn't restart it.)
        if !self.music_enabled || self.playlist.is_empty() {
            self.prepared_music=None;
            if let Some((_, c, _)) = self.music.take() {
                stop_sound(&c.sound);
            }
            return;
        }
        let n = self.playlist.len().max(1);
        self.ensure_order();
        let order=(self.shuffle && self.play_through).then_some(self.order.as_slice());
        let mut next = if let Some(index)=self.requested_track {index.min(n-1)} else {match &self.music {
            Some((i, _, _)) if self.skip != 0 => step(order, *i, self.skip, n),
            Some((i, _, end)) if now >= *end => if self.loop_track || !self.play_through { *i } else { step(order, *i, 1, n) },
            Some((i,_,end)) => {
                // One short lookahead window; do not retain a whole playlist in RAM.
                if n>1 && *end-now<2.0 && !self.loop_track && self.play_through {
                    let name=self.playlist[step(order,*i,1,n)].0.clone();self.request(&name,true);
                }
                return;
            },
            None => self.requested_track.unwrap_or_else(||order.and_then(|o|o.first().copied()).unwrap_or(0)).min(n-1),
        }};
        for _ in 0..n{
            if !self.failed_music.contains(&self.playlist[next].0){break;}
            next=(next+1)%n;
        }
        if self.failed_music.contains(&self.playlist[next].0){return;}
        // Keep shuffle/manual targets stable while the worker is decoding.
        self.requested_track=Some(next);
        if self.music.as_ref().is_some_and(|(i,_,_)|*i==next) && self.skip==0{
            let (_,c,end)=self.music.as_mut().unwrap();
            stop_sound(&c.sound);play_sound(&c.sound,PlaySoundParams{looped:false,volume:self.music_volume * gain()});
            *end=now+c.secs.max(1.0);self.requested_track=None;self.prepared_music=None;return;
        }
        let name=self.playlist[next].0.clone();
        if self.prepared_music.as_ref().is_some_and(|(n,_)|n!=&name){self.prepared_music=None;}
        if self.prepared_music.as_ref().is_none_or(|(n,_)|n!=&name){self.request(&name,true);return;}
        let prepared=self.prepared_music.take().unwrap().1;
        let c=self.install(prepared);
        self.skip=0;self.requested_track=None;
        if let Some((_,old,_))=self.music.take(){stop_sound(&old.sound);}
        play_sound(&c.sound,PlaySoundParams{looped:false,volume:self.music_volume * gain()});
        let end=now+c.secs.max(1.0);self.music=Some((next,c,end));
    }

    /// (clips loaded, clips missing, music track playing).
    pub fn stats(&self) -> (usize, usize, Option<&str>) {
        let ok = self.clips.values().filter(|c| c.is_some()).count();
        (ok, self.clips.len() - ok, self.track())
    }

    pub fn set_jukebox(&mut self,change:&crate::frontend::jukebox::Change){
        // A previewed Songs track plays on its own.
        let (playlist,selected)=match &change.preview{Some(p)=>(vec![p.clone()],0),None=>(change.tracks.clone(),change.selected)};
        let same_track=self.track().is_some_and(|id|playlist.get(selected).is_some_and(|(next,_)|next==id));
        if !same_track || !change.playing{
            if let Some((_,clip,_))=self.music.take(){stop_sound(&clip.sound);}
        }else if let Some((index,_,_))=self.music.as_mut(){*index=selected;}
        self.playlist=playlist;self.music_enabled=change.playing;self.jukebox=change.tracks.clone();
        self.requested_track=if same_track&&change.playing{None}else{Some(selected)};self.skip=0;
    }

    /// What plays where the player is (`place`): the place's own music (the title theme on the
    /// menus, the map's in a game), or in a game the jukebox playlist (`Place::use_jukebox` and
    /// tracks in it: usePlayList), then a map's music switch (SwitchNewMusicTrack: ignored with
    /// the jukebox on or boss music playing; the list becomes [map's, switched] and plays the
    /// switched one) and a boss's music while a boss is on the track (UpdateMusicFactory:
    /// AddBossTrack appends it and plays it; once the boss is gone the list's first track plays
    /// and the boss track is dropped). Without the playlist the track playing repeats (only
    /// usePlayList moves to the next one). On the jukebox screen the screen picks what plays.
    pub fn set_place(&mut self,place:&Place){
        if place.jukebox_screen{return;}
        let mut start=None;
        if !place.in_game{self.switched=None;self.seen_switch=None;self.boss=None;}
        if place.in_game&&self.seen_switch.as_deref()!=place.switched{
            self.seen_switch=place.switched.map(str::to_owned);
            if place.switched.is_none(){self.switched=None;}
            else if !place.use_jukebox&&self.boss.is_none(){self.switched=self.seen_switch.clone();start=Some(usize::MAX);}
        }
        if place.in_game&&self.boss.as_deref()!=place.boss{
            match place.boss{
                Some(b) if self.boss.is_none()=>{self.boss=Some(b.to_owned());start=Some(usize::MAX);}
                Some(_)=>{}
                None=>{self.boss=None;start=Some(0);}
            }
        }
        let track=|id:&str|(id.to_owned(),self.locs.get(id).cloned().unwrap_or_default());
        let (want,through)=music_for(place.track,&self.jukebox,place.in_game,place.use_jukebox,self.switched.as_deref().map(track),self.boss.as_deref().map(track));
        self.play_through=through;
        if start.is_none()&&self.playlist==want{return;}
        self.ensure_order();
        // (The start of the active list: the shuffled one's first with shuffle on.)
        let first=if self.shuffle&&through{self.order.first().copied().unwrap_or(0)}else{0};
        let at=match start{
            Some(usize::MAX)=>Some(want.len().saturating_sub(1)),
            Some(_)=>Some(first),
            // (Already playing one of them, e.g. the jukebox screen's preview of the title theme:
            // carry on with it.)
            None=>{
                let at=self.track().and_then(|id|want.iter().position(|(next,_)|next==id)).filter(|_|self.music_enabled);
                match (at,self.music.as_mut()){
                    (Some(i),Some((index,_,_)))=>{*index=i;self.requested_track=None;None}
                    _=>Some(first),
                }
            }
        };
        if let Some(i)=at{
            if self.track()!=want.get(i).map(|(id,_)|id.as_str()){if let Some((_,clip,_))=self.music.take(){stop_sound(&clip.sound);}}
            else if let Some((index,_,_))=self.music.as_mut(){*index=i;}
            self.requested_track=if self.music.is_some(){None}else{Some(i)};
        }
        self.playlist=want;self.music_enabled=true;self.skip=0;
    }

    /// Jukebox previous / next. Ignored while a boss's music plays (MiniJukeBoxPlayer.ChangeTrack
    /// @0x1818d1c10 returns on InGameMusicFactory.BossMusicIsPlaying).
    pub fn skip_track(&mut self, delta: i32) {
        if self.boss.is_some() { return; }
        self.skip = delta;
        self.requested_track=None;
    }

    /// The shuffle button (MiniJukeBoxPlayer.ShufflePlaylistClicked @0x1818d2330): nothing while
    /// a boss's music plays; else turning it on makes a new order (ReshufflePlaylist
    /// @0x1805207f0), and on or off it moves on to the next track of the order now in use.
    /// True when it changed.
    pub fn toggle_shuffle(&mut self) -> bool {
        if self.boss.is_some() { return false; }
        self.shuffle = !self.shuffle;
        if self.shuffle { self.order.clear(); self.ensure_order(); }
        self.skip_track(1);
        true
    }

    fn ensure_order(&mut self) {
        let n = self.jukebox.len();
        if self.shuffle && self.order.len() != n {
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            self.order = shuffled(n, seed);
        }
    }

    /// Clip name of the playing track.
    pub fn track(&self) -> Option<&str> {
        self.music.as_ref().and_then(|m| self.playlist.get(m.0)).map(|(id, _)| id.as_str())
    }

    /// Loc key of the playing track's jukebox name (MusicItem.locKey; "" when unknown).
    pub fn track_loc(&self) -> Option<&str> {
        self.music.as_ref().and_then(|m| self.playlist.get(m.0)).map(|(_, k)| k.as_str())
    }

    /// True when the in-game jukebox playlist controls (skip/loop/shuffle) should be shown.
    pub fn jukebox_controls(&self) -> bool {
        controls_shown(self.play_through, self.jukebox.len())
    }

    pub fn set_music_volume(&mut self, v: f32) {
        self.music_volume = v;
        if let Some((_, c, _)) = &self.music {
            set_sound_volume(&c.sound, v * gain());
        }
    }
}

/// The track `delta` on from `i`: previous / next (MiniJukeBoxPlayer.ChangeTrack @0x1818d1c10)
/// and the end of a track (InGameMusicFactory.UpdateMusicFactory @0x180520dd0) both step through
/// the list in use, wrapping: the shuffled order with shuffle on, else the playlist. A track not
/// in the order (the boss's) steps through the `n` playing ones.
fn step(order: Option<&[usize]>, i: usize, delta: i32, n: usize) -> usize {
    let wrap = |at: usize, len: usize| (at as i32 + delta).rem_euclid(len.max(1) as i32) as usize;
    match order.and_then(|o| o.iter().position(|&t| t == i).map(|p| (o, p))) {
        Some((o, p)) => o[wrap(p, o.len())],
        None => wrap(i, n),
    }
}

/// 0..n in a random order (the game's is a fresh `new Random()`: display only, not the game's RNG).
fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut x = seed | 1;
    for i in (1..n).rev() {
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        order.swap(i, (x % (i as u64 + 1)) as usize);
    }
    order
}

/// MiniJukeBoxPlayer's Start (VERIFIED-DECOMP <Start>d__14::MoveNext @0x1818daf10): the previous /
/// next / loop / shuffle buttons are active only with useJukeBox on and more than one track in
/// savedPlayList; otherwise only the playing track's name and progress show.
fn controls_shown(through: bool, saved_tracks: usize) -> bool {
    through && saved_tracks > 1
}

/// Output gain: 0 for screenshot and test runs (RRBTD6_AUTOTEST, or RRBTD6_MUTE), which play
/// everything as usual but silently; 1 otherwise.
/// Advanced > Mute in Background: set while the window is unfocused or minimized. Silences output
/// without touching the saved volumes.
static BG_MUTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_background_muted(on: bool) {
    BG_MUTED.store(on, std::sync::atomic::Ordering::Relaxed);
}

fn gain() -> f32 {
    if BG_MUTED.load(std::sync::atomic::Ordering::Relaxed) { return 0.0; }
    static MUTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *MUTED.get_or_init(|| std::env::var_os("RRBTD6_AUTOTEST").is_some() || std::env::var_os("RRBTD6_MUTE").is_some()) { 0.0 } else { 1.0 }
}

/// Where the player is, for `Audio::set_place`.
pub struct Place<'a>{
    /// The place's own music (clip id, loc key).
    pub track:&'a (String,String),
    pub in_game:bool,
    /// The Settings jukebox tick (ProfileModel.useJukeBox).
    pub use_jukebox:bool,
    pub jukebox_screen:bool,
    /// The track a map's PlayMusicUnityAction last switched to.
    pub switched:Option<&'a str>,
    /// The boss on the track's music (BossData.musicTrack).
    pub boss:Option<&'a str>,
}

/// The list that plays, and whether it plays through (usePlayList) rather than repeating its
/// track: a game's jukebox playlist when the jukebox tick is on and it has tracks, else the
/// place's own track (then a map switch's track after it); a boss's track last.
fn music_for(place:&(String,String),jukebox:&[(String,String)],in_game:bool,use_jukebox:bool,
    switched:Option<(String,String)>,boss:Option<(String,String)>)->(Vec<(String,String)>,bool){
    let through=in_game&&use_jukebox&&!jukebox.is_empty();
    let mut list=if through{jukebox.to_vec()}else{vec![place.clone()]};
    if in_game&&!through{list.extend(switched);}
    if in_game{list.extend(boss);}
    (list,through)
}
#[cfg(test)]
mod music_tests {
    #[test]
    fn next_previous_and_a_tracks_end_step_through_the_list_in_use(){
        use super::step;
        assert_eq!((step(None,0,1,3),step(None,2,1,3),step(None,0,-1,3)),(1,0,2));
        let order=[2,0,3,1];
        assert_eq!((step(Some(&order),2,1,4),step(Some(&order),1,1,4),step(Some(&order),2,-1,4)),(0,2,1));
        assert_eq!(step(Some(&order),4,1,5),0,"the boss's track, not in the order");
        for seed in 0..50{let mut o=super::shuffled(5,seed);o.sort();assert_eq!(o,[0,1,2,3,4]);}
        assert_ne!(super::shuffled(8,1),super::shuffled(8,99));
        assert!(super::shuffled(0,1).is_empty());
    }
    #[test]
    fn the_buttons_need_the_tick_and_two_tracks(){
        assert!(super::controls_shown(true,2));
        assert!(!super::controls_shown(true,1)&&!super::controls_shown(true,0)&&!super::controls_shown(false,9));
    }
    #[test]
    fn menus_play_the_title_theme_and_games_the_playlist_only_with_the_jukebox_on(){
        let t=|id:&str|(id.to_string(),String::new());
        let (title,map,list)=(t("MusicTitle"),t("MusicDarkA"),vec![t("MusicHaunted"),t("MusicTitle")]);
        let f=|p:&(String,String),l:&[(String,String)],g,u|super::music_for(p,l,g,u,None,None);
        assert_eq!(f(&title,&list,false,true),(vec![title.clone()],false));
        assert_eq!(f(&map,&list,true,false),(vec![map.clone()],false));
        assert_eq!(f(&map,&list,true,true),(list.clone(),true));
        assert_eq!(f(&map,&[],true,true),(vec![map.clone()],false));
        // Skull Peak's eruption: [map's, switched]; a boss's track last, also after the playlist.
        let (jaloon,boss)=(t("MusicTribesJaloonMix"),t("MusicBossBloonarius"));
        assert_eq!(super::music_for(&map,&list,true,false,Some(jaloon.clone()),None),(vec![map.clone(),jaloon.clone()],false));
        assert_eq!(super::music_for(&map,&list,true,true,Some(jaloon.clone()),Some(boss.clone())),(vec![list[0].clone(),list[1].clone(),boss.clone()],true));
        assert_eq!(super::music_for(&title,&list,false,false,Some(jaloon),Some(boss)),(vec![title],false));
    }
}

/// Menu sounds to play (a screen opening: the Level Up screen; clicks, ui_sound.rs): clip, volume
/// (times the SFX slider's), when it's due.
/// `alone`: one of this clip at a time, the new one cuts it (a map's sounds: a group of their own by clip, limit 1).
struct UiSound { name: String, volume: f32, due: f64, alone: bool, voice: bool }
/// Which slider a sound follows: the hero slider's volume for a hero's line, else the sound effects'.
pub(crate) fn volume_of(voice: bool, sfx: f32, hero: f32) -> f32 {
    if voice { hero } else { sfx }
}
/// A held volume slider's sound (BTD6's PlaySoundOnDrag: it starts when the slider is pressed and stops when it is let
/// go). `row`: music, sound effects, hero.
pub(crate) fn drag_preview(row: usize) -> Option<(&'static str, bool)> {
    [None, Some(("UITick01", false)), Some(("SelectQuincy01", true))].get(row).copied().flatten()
}
/// The held slider changed: the sound of the one let go stops, the one of the newly held starts.
pub fn drag_slider(was: Option<usize>, held: Option<usize>) {
    if was == held { return; }
    for (row, volume) in [(was, 0.0), (held, 1.0)] {
        if let Some((name, voice)) = row.and_then(drag_preview) {
            UI_QUEUE.lock().unwrap().push(UiSound { name: name.to_owned(), volume, due: sound_clock(), alone: true, voice });
        }
    }
}
static UI_QUEUE: std::sync::Mutex<Vec<UiSound>> = std::sync::Mutex::new(Vec::new());
pub fn queue_ui(name: &str) {
    queue_ui_sound(name, 1.0, 0.0);
}
/// A UI clip at `volume` (AudioFactory.PlaySoundFromUnity's: the FX slider's volume times it),
/// `delay` seconds from now.
pub fn queue_ui_sound(name: &str, volume: f32, delay: f32) {
    let due = sound_clock() + delay.max(0.0) as f64;
    UI_QUEUE.lock().unwrap().push(UiSound { name: name.to_owned(), volume, due, alone: false, voice: false });
}
/// The queued UI sounds due by `now`, the same clip once (one click asked twice in a frame).
fn due_ui(queue: &mut Vec<UiSound>, now: f64) -> Vec<(String, f32, bool, bool)> {
    let mut out: Vec<(String, f32, bool, bool)> = Vec::new();
    queue.retain(|s| {
        if s.due > now { return true; }
        if !out.iter().any(|(n, ..)| *n == s.name) { out.push((s.name.clone(), s.volume, s.alone, s.voice)); }
        false
    });
    out
}
#[cfg(test)]
mod ui_queue_tests {
    #[test]
    fn each_slider_alone_decides_its_own_sounds() {
        // (Hero lines follow the hero slider only, everything else the effects slider only, muted or not.)
        assert_eq!((super::volume_of(true, 0.0, 1.0), super::volume_of(true, 1.0, 0.0), super::volume_of(true, 0.3, 0.7)), (1.0, 0.0, 0.7));
        assert_eq!((super::volume_of(false, 1.0, 0.0), super::volume_of(false, 0.0, 1.0), super::volume_of(false, 0.3, 0.7)), (1.0, 0.0, 0.3));
        assert_eq!([0, 1, 2].map(super::drag_preview), [None, Some(("UITick01", false)), Some(("SelectQuincy01", true))]);
    }

    #[test]
    fn ui_sounds_wait_for_their_delay_and_play_once_a_frame() {
        let now = 10.0;
        let s = |name: &str, volume: f32, delay: f32| super::UiSound { name: name.into(), volume, due: now + delay as f64, alone: name.starts_with("Map"), voice: false };
        let mut q = vec![s("UIClick02", 1.0, 0.0), s("UIClick02", 1.0, 0.0), s("UIReturn02", 0.5, 0.0), s("UIReturn01", 1.0, 0.2)];
        assert_eq!(super::due_ui(&mut q, now), vec![("UIClick02".to_string(), 1.0, false, false), ("UIReturn02".to_string(), 0.5, false, false)]);
        assert_eq!(q.len(), 1);
        assert!(super::due_ui(&mut q, now + 0.1).is_empty());
        assert_eq!(super::due_ui(&mut q, now + 0.25), vec![("UIReturn01".to_string(), 1.0, false, false)]);
    }
}

#[cfg(test)]
mod loop_tests {
    use super::loop_changes;
    #[test]
    fn a_stop_is_heard_only_as_the_match_steps_on() {
        let said = ("geared".to_string(), vec![5, 6], 100, 0.0);
        assert_eq!(loop_changes(&said, "geared", &[6], 101), [5]);
        assert!(loop_changes(&said, "geared", &[6], 100).is_empty(), "paused");
        assert!(loop_changes(&said, "geared", &[], 0).is_empty(), "a new match");
        assert!(loop_changes(&said, "tutorial", &[], 200).is_empty(), "another map");
    }
}
