//! A computer with Forgaya and an account, without anything between them.

use std::collections::BTreeMap;
use std::time::Duration;

use forgaya_core::{
    AccountPlace, AccountTitle, AccountVideo, EpisodePlace, JoinedTitle, Moment, PlaceToSend,
    PlaybackPosition, RememberedTitle, TitleHere, VideoHere, VideoToSend, Watch, join_title,
    take_back,
};

pub const COPY: &str = "Tide/Tide S01E01.mkv";

pub type Video = Option<EpisodePlace>;

#[allow(clippy::unnecessary_wraps, reason = "a movie is `None`")]
pub fn episode(episode: u16) -> Video {
    Some(EpisodePlace { season: 1, episode })
}

/// A place in a video of 100 seconds.
pub fn second(second: u64) -> PlaybackPosition {
    PlaybackPosition::new(Duration::from_secs(second), Duration::from_secs(100)).unwrap()
}

/// One title on one computer.
#[derive(Clone, Default)]
pub struct Computer {
    pub here: TitleHere,
    pub remembered: Option<RememberedTitle>,
    pub starts_at: i64,
    /// How wrong its clock is. The website has the right time.
    pub clock: i64,
    /// The viewer said that a file here is another title.
    pub is_corrected: bool,
}

impl Computer {
    pub fn newest(&self) -> i64 {
        let times = self.here.values().map(|video| video.watch.changed_at);
        times.max().unwrap_or(0)
    }

    /// Changes a video as the viewer does. It is always newer than all before.
    pub fn change(&mut self, video: Video, now: i64, change: impl FnOnce(Watch, i64) -> Watch) {
        let now = (now + self.clock).max(self.newest() + 1);
        let here = self.here.entry(video).or_insert_with(|| VideoHere {
            watch: Watch::default(),
            last: video.map_or(0, |place| place.episode),
        });
        here.watch = change(here.watch.clone(), now);
    }

    pub fn mark(&mut self, video: Video, watched: bool, now: i64) {
        self.change(video, now, |watch, now| watch.marked(watched, now));
    }

    pub fn play(&mut self, video: Video, to: u64, now: i64) {
        self.change(video, now, |watch, now| {
            watch.reached(second(to), COPY, now)
        });
    }

    /// Its file holds the episodes from this one to `last`.
    pub fn holds_until(&mut self, first: u16, last: u16) {
        self.change(episode(first), 0, |watch, _| watch);
        self.here.get_mut(&episode(first)).unwrap().last = last;
    }

    /// Watched or not, the second and the time.
    pub fn known(&self, video: Video) -> (bool, Option<u64>, i64) {
        let watch = self.here.get(&video).map(|here| here.watch.clone());
        let watch = watch.unwrap_or_default();
        let second = watch.position.map(|position| position.elapsed().as_secs());
        (watch.watched, second, watch.changed_at)
    }

    pub fn join(&mut self, account: &Account, now: i64, is_answer: bool) -> JoinedTitle {
        let newest = self.newest();
        let moment = Moment {
            now: (now + self.clock).max(newest),
            newest,
            starts_at: self.starts_at,
            is_answer,
        };
        let here = match (&account.0, &self.remembered) {
            (Some(said), Some(remembered)) if self.is_corrected => {
                take_back(&self.here, remembered, said, moment).here
            }
            _ => self.here.clone(),
        };
        let joined = join_title(&here, self.remembered.as_ref(), account.0.as_ref(), moment);
        let has_a_name = !self.is_corrected || !self.here.is_empty();
        for (video, watch) in joined.here.iter().filter(|_| has_a_name) {
            let last = video.map_or(0, |place| place.episode);
            self.here
                .entry(*video)
                .or_insert(VideoHere {
                    watch: Watch::default(),
                    last,
                })
                .watch = watch.clone();
        }
        if let Some(remembered) = &joined.remember {
            self.remembered = Some(remembered.clone());
        }
        joined
    }

    /// The viewer says that these files are another title, so what was watched of them goes
    /// with them.
    pub fn correct(&mut self, is_wrong: impl Fn(Video) -> bool) {
        self.here.retain(|video, _| !is_wrong(*video));
        self.is_corrected = true;
    }

    /// Whether all that the account has of the title came from here and has to go.
    pub fn is_all_ours(&self, account: &Account) -> bool {
        let moment = Moment {
            now: self.newest(),
            newest: self.newest(),
            starts_at: 0,
            is_answer: false,
        };
        let remembered = self.remembered.as_ref().unwrap();
        take_back(&self.here, remembered, account.0.as_ref().unwrap(), moment).is_all_ours
    }

    /// Syncs once, and gives what was sent.
    pub fn sync(&mut self, account: &mut Account, now: i64) -> Vec<VideoToSend> {
        let mut sent = self.join(account, now, false).send;
        let all = sent.clone();
        for _ in 0..3 {
            if sent.is_empty() {
                break;
            }
            account.receive(&sent, now);
            sent = self.join(account, now, true).send;
        }
        all
    }

    /// Syncs, but the connection is lost before the account answers.
    pub fn sync_without_an_answer(&mut self, account: &mut Account, now: i64) {
        let sent = self.join(account, now, false).send;
        account.receive(&sent, now);
    }
}

/// The title in the account, with the rules of `docs/trackit.md`.
#[derive(Clone, Default, Debug)]
pub struct Account(pub Option<AccountTitle>);

impl Account {
    /// The title, which is added if it is not there.
    fn title(&mut self, now: i64) -> &mut AccountTitle {
        self.0.get_or_insert_with(|| AccountTitle {
            added_at: Some(now),
            changed_at: now,
            ..AccountTitle::default()
        })
    }

    /// The viewer removes the title on the website and adds it again.
    pub fn add_again(&mut self, now: i64) {
        self.0 = None;
        self.title(now);
    }

    pub fn receive(&mut self, videos: &[VideoToSend], now: i64) {
        let is_wanted = videos
            .iter()
            .any(|video| video.watched == Some(true) || matches!(video.place, PlaceToSend::At(_)));
        if videos.is_empty() || (self.0.is_none() && !is_wanted) {
            return;
        }
        let before = self.0.clone();
        let title = self.title(now);
        for video in videos {
            let known = title.videos.entry(video.episode).or_default();
            let was_watched = known.watched;
            known.watched = video.watched.unwrap_or(known.watched);
            let is_finished = known.watched && !was_watched;
            if video.place == PlaceToSend::Unchanged && is_finished {
                known.place = None;
            }
            if known.place.is_some_and(|place| place.at > video.at) {
                continue;
            }
            match video.place {
                PlaceToSend::Unchanged => {}
                PlaceToSend::Nowhere => known.place = None,
                PlaceToSend::At(position) => {
                    known.place = Some(AccountPlace {
                        position,
                        at: video.at,
                    });
                }
            }
        }
        title
            .videos
            .retain(|_, video| *video != AccountVideo::default());
        if before.as_ref() != Some(&*title) {
            title.changed_at = now;
        }
    }

    pub fn watched(videos: &[Video], changed_at: i64) -> Self {
        let mut account = Self::default();
        for video in videos {
            account.mark(*video, true, changed_at);
        }
        account
    }

    /// Marks it on the website. When it becomes watched, its place goes.
    pub fn mark(&mut self, video: Video, watched: bool, now: i64) {
        let title = self.title(now);
        let known = title.videos.entry(video).or_default();
        known.place = known.place.filter(|_| known.watched || !watched);
        known.watched = watched;
        title
            .videos
            .retain(|_, video| *video != AccountVideo::default());
        title.changed_at = now;
    }

    /// The website has this place, with a time that it made up.
    pub fn place(&mut self, video: Video, to: u64, at: i64) {
        let title = self.0.get_or_insert_default();
        title.videos.entry(video).or_default().place = Some(AccountPlace {
            position: second(to),
            at,
        });
    }

    pub fn known(&self, video: Video) -> (bool, Option<u64>) {
        let title = self.0.as_ref().expect("the account has the title");
        let known = title.videos.get(&video).copied().unwrap_or_default();
        let second = known.place.map(|place| place.position.elapsed().as_secs());
        (known.watched, second)
    }

    pub fn has(&self) -> bool {
        self.0.is_some()
    }

    pub fn all(&self) -> BTreeMap<Video, AccountVideo> {
        self.0.clone().unwrap_or_default().videos
    }
}
