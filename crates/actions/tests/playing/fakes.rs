use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use forgaya_actions::{
    PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession, ProgressStore, Rhythm,
    StoreError,
};
use forgaya_core::{PlaybackPosition, Progress, TitleKey, VideoKey, Watch};

pub type Answer = Result<PlaybackStatus, PlayerError>;

/// Everything that happened, in order, such as `save 5` and `close`.
pub type Log = Rc<RefCell<Vec<String>>>;

/// A player with a script for each time it is opened. It says one line at each look.
pub struct ScriptedPlayer {
    pub log: Log,
    scripts: RefCell<VecDeque<Vec<Answer>>>,
    pub opened: RefCell<Vec<PlayRequest>>,
}

impl ScriptedPlayer {
    pub fn new(log: &Log, scripts: Vec<Vec<Answer>>) -> Self {
        Self {
            log: Rc::clone(log),
            scripts: RefCell::new(scripts.into()),
            opened: RefCell::default(),
        }
    }
}

struct ScriptedSession {
    log: Log,
    /// So does a player with a script of two lines.
    closes_at_once: bool,
    script: VecDeque<Answer>,
}

impl Player for ScriptedPlayer {
    fn open(&self, request: &PlayRequest) -> Result<Box<dyn PlayerSession>, PlayerError> {
        self.opened.borrow_mut().push(request.clone());
        let script = self.scripts.borrow_mut().pop_front();
        let script = script.ok_or(PlayerError::CouldNotStart(std::io::ErrorKind::Other.into()))?;
        Ok(Box::new(ScriptedSession {
            log: Rc::clone(&self.log),
            closes_at_once: script.len() == 2,
            script: script.into(),
        }))
    }
}

impl PlayerSession for ScriptedSession {
    fn status(&mut self) -> Answer {
        self.script
            .pop_front()
            .expect("the player was asked again after it closed")
    }

    fn closed_at_once(&self) -> bool {
        self.closes_at_once
    }

    fn close(&mut self) -> Result<(), PlayerError> {
        self.log.borrow_mut().push("close".to_owned());
        Ok(())
    }
}

/// A clock that moves on half a second at each look, and stops after some of them.
pub struct FakeRhythm {
    looks: Cell<u32>,
    stop_after: u32,
}

impl FakeRhythm {
    pub fn stopping_after(looks: u32) -> Self {
        Self {
            looks: Cell::new(0),
            stop_after: looks,
        }
    }

    pub fn endless() -> Self {
        Self::stopping_after(u32::MAX)
    }
}

impl Rhythm for FakeRhythm {
    fn wait(&self) -> bool {
        self.looks.set(self.looks.get() + 1);
        self.looks.get() < self.stop_after
    }

    fn elapsed(&self) -> Duration {
        Duration::from_millis(500) * self.looks.get()
    }

    fn now(&self) -> i64 {
        1_000_000 + i64::from(self.looks.get() / 2)
    }
}

/// Progress kept in memory. It writes each saved second in the log.
#[derive(Default)]
pub struct FakeProgress {
    pub progress: Progress,
    pub log: Log,
    /// How many of the next changes fail.
    pub failures: usize,
    /// What the viewer marks by hand while a video plays: before which change, and as what.
    pub marks: Vec<(usize, bool)>,
}

impl ProgressStore for FakeProgress {
    fn progress(&self) -> Result<Progress, StoreError> {
        Ok(self.progress.clone())
    }

    fn change_watches(
        &mut self,
        videos: &[VideoKey],
        now: i64,
        change: &dyn Fn(Watch, i64) -> Watch,
    ) -> Result<(), StoreError> {
        if self.failures > 0 {
            self.failures -= 1;
            return Err(StoreError("the disk is full".into()));
        }
        for video in videos {
            let changes = self.log.borrow().len();
            let mut before = self.progress.about(video);
            if let Some((_, watched)) = self.marks.iter().find(|(at, _)| *at == changes) {
                before = before.marked(*watched, now);
            }
            let watch = change(before.clone(), now);
            self.log.borrow_mut().push(match watch.position {
                _ if watch == before => "nothing new".to_owned(),
                Some(position) => format!("save {}", position.elapsed().as_secs()),
                None => "save the end".to_owned(),
            });
            self.progress.videos.insert(video.clone(), watch);
        }
        Ok(())
    }

    fn put_away(&mut self, titles: &[TitleKey], now: i64) -> Result<(), StoreError> {
        let titles = titles.iter().map(|title| (title.clone(), now));
        self.progress.put_away.extend(titles);
        Ok(())
    }
}

/// A second of a video that is 100 seconds long.
pub fn second(second: u64) -> PlaybackPosition {
    PlaybackPosition::new(Duration::from_secs(second), Duration::from_secs(100)).unwrap()
}
