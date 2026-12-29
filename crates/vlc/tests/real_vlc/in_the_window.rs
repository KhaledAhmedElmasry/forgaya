//! What the viewer does in the window of VLC, and what VLC shows. The tests do it
//! through the same web interface that Forgaya reads, and find its password in the
//! words that VLC was started with.

use std::cell::{Cell, RefCell};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::prelude::{BASE64_STANDARD, Engine as _};
use forgaya_actions::{
    NowPlaying, PlayNews, PlayRequest, PlaybackStatus, Player, ProgressStore, Rhythm, StoreError,
    VideoToPlay, play_video,
};
use forgaya_core::{Progress, TitleKey, TitleKind, VideoKey, Watch};
use forgaya_vlc::VlcPlayer;
use serde_json::Value;

use super::{first_position, make_film, make_film_named, open, open_with, vlc, wait_for};

/// The hands of the viewer on the VLC that plays `film`.
struct Hands {
    address: String,
    login: String,
}

fn words_of_vlc_with(film: &Path) -> Option<Vec<String>> {
    fs::read_dir("/proc")
        .unwrap()
        .filter_map(|process| fs::read(process.ok()?.path().join("cmdline")).ok())
        .map(|words| {
            words
                .split(|byte| *byte == 0)
                .map(|word| String::from_utf8_lossy(word).into_owned())
                .collect::<Vec<_>>()
        })
        .find(|words| words[0].ends_with("vlc") && words.iter().any(|w| film == Path::new(w)))
}

impl Hands {
    fn on(film: &Path) -> Self {
        let words = wait_for(|| words_of_vlc_with(film));
        let value = |name| {
            words
                .iter()
                .find_map(|word| word.strip_prefix(name))
                .unwrap()
        };
        Self {
            address: format!(
                "http://127.0.0.1:{}/requests/status.json",
                value("--http-port=")
            ),
            login: BASE64_STANDARD.encode(format!(":{}", value("--http-password="))),
        }
    }

    fn ask(&self, command: &str) -> Value {
        let agent = ureq::Agent::config_builder()
            .proxy(None)
            .build()
            .new_agent();
        let answer = agent
            .get(format!("{}{command}", self.address))
            .header("Authorization", format!("Basic {}", self.login))
            .call()
            .unwrap()
            .body_mut()
            .read_to_string()
            .unwrap();
        serde_json::from_str(&answer).unwrap()
    }

    /// Opens another file in the same window. Its name has no special letters.
    fn open(&self, film: &Path) {
        self.ask(&format!("?command=in_play&input=file://{}", film.display()));
        wait_for(|| (self.file_name() == film.file_name()?.to_str()?).then_some(()));
    }

    fn file_name(&self) -> String {
        let status = self.ask("");
        let name = &status["information"]["category"]["meta"]["filename"];
        name.as_str().unwrap_or_default().to_owned()
    }

    /// The subtitles that can be switched on, by language or else by the name of the file.
    fn subtitles(&self) -> Vec<String> {
        let status = self.ask("");
        let tracks = status["information"]["category"].as_object().unwrap();
        let mut languages: Vec<_> = tracks
            .values()
            .filter(|track| track["Type"] == "Subtitle")
            .map(|track| track["Language"].as_str().unwrap_or_default())
            .map(|name| name.rsplit('/').next().unwrap_or(name).to_owned())
            .collect();
        languages.sort();
        languages
    }
}

#[test]
#[ignore = "opens the real VLC"]
fn the_place_in_another_file_is_never_taken_for_ours() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());
    let other = make_film_named(folder.path(), "other.mp4", Duration::from_secs(90));
    let mut session = open(&film, Duration::from_secs(60));
    let before = first_position(&mut *session);
    let viewer = Hands::on(&film);

    viewer.open(&other);

    // It starts at its own beginning, and not where ours was.
    assert!(viewer.ask("")["time"].as_u64().unwrap() < 10);
    let looking = Instant::now();
    while looking.elapsed() < Duration::from_secs(4) {
        assert_eq!(session.status().unwrap(), PlaybackStatus::Loading);
    }

    viewer.ask("?command=pl_previous");
    let after = first_position(&mut *session);
    assert_eq!(after.length(), before.length());
    session.close().unwrap();
}

#[test]
#[ignore = "opens the real VLC"]
fn all_subtitles_can_be_switched_on_and_none_is_there_twice() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film_named(folder.path(), "film.mp4", Duration::from_secs(60));
    let line = "1\n00:00:01,000 --> 00:00:50,000\nPaper boats\n";
    let subtitles: Vec<PathBuf> = [
        // VLC would find this one by itself too.
        "film.en.srt",
        "a, b & c #1; 50%.fr.srt",
        "صوت و صورة.ar.srt",
        "Subs/plain.srt",
    ]
    .into_iter()
    .map(|name| {
        let subtitle = folder.path().join(name);
        fs::create_dir_all(subtitle.parent().unwrap()).unwrap();
        fs::write(&subtitle, line).unwrap();
        subtitle
    })
    .collect();

    let mut session = open_with(&film, Duration::ZERO, subtitles);
    first_position(&mut *session);

    assert_eq!(
        wait_for(|| Some(Hands::on(&film).subtitles()).filter(|found| found.len() >= 4)),
        ["Arabic", "English", "French", "plain"]
    );
    session.close().unwrap();
}

/// Progress in memory, for the way from Play to what is saved.
#[derive(Default)]
struct Memory(Progress);

impl ProgressStore for Memory {
    fn progress(&self) -> Result<Progress, StoreError> {
        Ok(self.0.clone())
    }

    fn change_watches(
        &mut self,
        videos: &[VideoKey],
        now: i64,
        change: &dyn Fn(Watch, i64) -> Watch,
    ) -> Result<(), StoreError> {
        for video in videos {
            let watch = change(self.0.about(video), now);
            self.0.videos.insert(video.clone(), watch);
        }
        Ok(())
    }

    fn put_away(&mut self, _: &[TitleKey], _: i64) -> Result<(), StoreError> {
        Ok(())
    }
}

/// The real time. It stops when `until` says so.
struct RealTime<'a> {
    start: Instant,
    until: &'a dyn Fn() -> bool,
}

impl Rhythm for RealTime<'_> {
    fn wait(&self) -> bool {
        std::thread::sleep(Duration::from_millis(200));
        !(self.until)()
    }

    fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    fn now(&self) -> i64 {
        1000
    }
}

fn video(film: &Path) -> VideoToPlay {
    VideoToPlay {
        name: VideoKey {
            title: TitleKey::new(TitleKind::Movie, "Paper Boats", None),
            episode: None,
        },
        version: "Paper Boats.mp4".to_owned(),
        file: film.to_owned(),
        subtitles: Vec::new(),
    }
}

/// Plays a film from here until it ends, or until `until` says so.
fn play(film: &Path, start_at: u64, until: &dyn Fn(u64) -> bool) -> (bool, Watch) {
    play_in(&vlc(), film, start_at, until)
}

fn play_in(
    vlc: &VlcPlayer,
    film: &Path,
    start_at: u64,
    until: &dyn Fn(u64) -> bool,
) -> (bool, Watch) {
    let (video, mut memory) = (video(film), Memory::default());
    let seconds = Cell::new(0);
    let finished = play_video(
        vlc,
        &mut memory,
        &video,
        Duration::from_secs(start_at),
        &RealTime {
            start: Instant::now(),
            until: &|| until(seconds.get()),
        },
        &mut |news| {
            if let PlayNews::At(position) = news {
                seconds.set(position.elapsed().as_secs());
            }
        },
    )
    .unwrap();
    (finished, memory.0.about(&video.name))
}

#[test]
#[ignore = "opens the real VLC"]
fn from_play_to_what_is_saved() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());

    let (finished, watch) = play(&film, 60, &|second| second >= 63);
    let stopped_at = watch.position.unwrap().elapsed().as_secs();
    assert!((63..=65).contains(&stopped_at), "{stopped_at}");
    assert!(!finished && !watch.watched);
    assert_eq!(words_of_vlc_with(&film), None, "VLC is still open");

    let (finished, watch) = play(&film, 116, &|_| false);
    assert!(finished && watch.watched);
    assert_eq!(watch.position, None);

    // It is past the end, so it starts again.
    let (_, watch) = play(&film, 500, &|second| second >= 2);
    assert!(watch.position.unwrap().elapsed().as_secs() < 5);
}

#[test]
#[ignore = "opens the real VLC"]
fn the_first_vlc_is_closed_when_a_second_video_opens() {
    let folder = tempfile::tempdir().unwrap();
    let first = make_film_named(folder.path(), "first.mp4", Duration::from_secs(60));
    let second = make_film_named(folder.path(), "second.mp4", Duration::from_secs(60));
    let now = Arc::new(NowPlaying::default());
    let start = |film: &Path| {
        let film = film.to_owned();
        now.play::<()>(move |stopping, opened| {
            let session = RefCell::new(open(&film, Duration::ZERO));
            opened();
            while stopping.wait(Duration::from_millis(200)) {
                session.borrow_mut().status().unwrap();
            }
            session.borrow_mut().close().unwrap();
            Ok(())
        })
        .unwrap();
    };

    start(&first);
    wait_for(|| words_of_vlc_with(&first));
    start(&second);
    assert_eq!(words_of_vlc_with(&first), None);
    wait_for(|| words_of_vlc_with(&second));

    now.play::<()>(|_, _| Ok(())).unwrap();
    assert_eq!(words_of_vlc_with(&second), None);
}

// VLC keeps these settings for all its windows until the viewer changes them back.
#[test]
#[ignore = "opens the real VLC"]
fn vlc_closes_at_the_end_whatever_the_viewer_set_it_to() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());

    for setting in [
        "loop=1",
        "repeat=1",
        "input-repeat=3",
        "play-and-pause=1",
        "playlist-autostart=0",
    ] {
        let settings = folder.path().join("vlcrc");
        fs::write(&settings, format!("[core]\n{setting}\n")).unwrap();
        let vlc = folder.path().join("vlc");
        let script = format!("exec /usr/bin/vlc --config={} \"$@\"", settings.display());
        fs::write(&vlc, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&vlc, fs::Permissions::from_mode(0o755)).unwrap();

        let mut session = VlcPlayer::new(vlc)
            .open(&PlayRequest {
                video: film.clone(),
                start_at: Duration::from_secs(117),
                ..PlayRequest::default()
            })
            .unwrap();

        let opened = Instant::now();
        while session.status().unwrap() != PlaybackStatus::Closed {
            assert!(opened.elapsed() < Duration::from_secs(8), "{setting}");
            std::thread::sleep(Duration::from_millis(200));
        }
        assert!(!session.closed_at_once(), "{setting}");
    }
}

// A slow computer needs longer to open VLC than VLC needs to close again.
#[test]
#[ignore = "opens the real VLC"]
fn a_minute_past_the_end_starts_again_also_when_vlc_opens_slowly() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());
    let vlc = folder.path().join("vlc");
    fs::write(&vlc, "#!/bin/sh\nsleep 4\nexec /usr/bin/vlc \"$@\"\n").unwrap();
    fs::set_permissions(&vlc, fs::Permissions::from_mode(0o755)).unwrap();

    let (_, watch) = play_in(&VlcPlayer::new(vlc), &film, 500, &|second| second >= 2);

    assert!(watch.position.unwrap().elapsed().as_secs() < 5);
}
