//! A computer with Forgaya on it: real saved data and the real way to TrackIt, with no
//! window and no disk full of videos.

use std::path::PathBuf;
use std::time::Duration;

use crate::entrance::log_in;
use forgaya_actions::{
    Account, AccountStore, Dated, FileChanges, LibraryFolders, LibraryStore, MatchStore, MediaKind,
    ProgressStore, SavedMatch, SignIn, SyncEnd, SyncError, answer_joining, end_sign_in, keep_name,
    saved_library, set_watched, start_sign_in, sync,
};
use forgaya_core::{
    CatalogTitle, EpisodePlace, FoundFile, MatchState, PlaybackPosition, TitleKey, TitleKind,
    VideoKey, Watch, join_same_titles,
};
use forgaya_store::SqliteStore;
use forgaya_trackit::TrackIt;
use tempfile::TempDir;

pub const PASSWORD: &str = "made-up-password1";

pub struct Computer {
    _disk: TempDir,
    pub path: PathBuf,
    pub store: SqliteStore,
    address: String,
    pub sign_in: Option<SignIn>,
    pub visit: i64,
}

impl Computer {
    /// `address` is where its TrackIt is.
    pub fn new(address: &str) -> Self {
        let disk = tempfile::tempdir().unwrap();
        let path = disk.path().join("forgaya.db");
        let mut store = SqliteStore::open(&path).unwrap();
        store
            .change_folders(&LibraryFolders {
                main: PathBuf::from("/media"),
                movies: "Films".to_owned(),
                series: "Shows".to_owned(),
            })
            .unwrap();
        Self {
            _disk: disk,
            path,
            store,
            address: address.to_owned(),
            sign_in: None,
            visit: 0,
        }
    }

    pub fn signed_in(address: &str, email: &str) -> Self {
        let mut computer = Self::new(address);
        computer.sign_in(email);
        computer
    }

    pub fn sign_in(&mut self, email: &str) {
        self.sign_in = Some(log_in(&self.address, email, PASSWORD));
        self.visit = start_sign_in(&mut self.store, email, true).unwrap().visit;
    }

    pub fn answer(&mut self, add: bool) {
        self.visit = answer_joining(&mut self.store, add).unwrap().visit;
    }

    pub fn sign_out(&mut self) {
        end_sign_in(&mut self.store, self.visit, false).unwrap();
        self.sign_in = None;
    }

    fn change_files(&mut self, kind: MediaKind, saved: &[&str], removed: &[&str]) {
        let changes = FileChanges {
            saved: saved
                .iter()
                .map(|path| FoundFile {
                    path: (*path).to_owned(),
                    size: 900_000_000,
                    modified: 1,
                })
                .collect(),
            removed: removed.iter().map(|path| (*path).to_owned()).collect(),
        };
        self.store.save_changes(&[(kind, changes)]).unwrap();
    }

    pub fn add_movies(&mut self, files: &[&str]) {
        self.change_files(MediaKind::Movies, files, &[]);
    }

    pub fn add_episodes(&mut self, files: &[&str]) {
        self.change_files(MediaKind::Series, files, &[]);
    }

    pub fn remove_episodes(&mut self, files: &[&str]) {
        self.change_files(MediaKind::Series, &[], files);
    }

    /// Says which title of TMDB a name is.
    pub fn match_to(&mut self, kind: TitleKind, name: &str, id: u32, state: MatchState) {
        let saved = SavedMatch {
            state,
            id: Some(id),
            decided_at: 1,
        };
        let key = TitleKey::new(kind, name, None);
        self.store.save_match(&key, saved).unwrap();
        let title = Dated {
            value: CatalogTitle {
                id,
                title: format!("Title {id}"),
                year: Some(2015),
                last_year: Some(2019),
                ..CatalogTitle::default()
            },
            read_at: i64::MAX,
        };
        self.store.save_title(kind, &title).unwrap();
    }

    /// The viewer wants the name of the file, and no title of TMDB.
    pub fn keep_name(&mut self, kind: TitleKind, name: &str) {
        keep_name(&mut self.store, &TitleKey::new(kind, name, None), 1).unwrap();
    }

    /// 150 movies and a series, `Harbor` with the number 7, with 2,500 episodes. All of
    /// them are matched and watched.
    pub fn watch_thousands(&mut self, now: i64) {
        let movies: Vec<_> = (0..150)
            .map(|number| format!("Boat Number {number}x.mkv"))
            .collect();
        self.add_movies(&movies.iter().map(String::as_str).collect::<Vec<_>>());
        let episodes: Vec<_> = (1..=2_500)
            .map(|number| {
                let (season, episode) = (number / 500 + 1, number % 500 + 1);
                format!("Harbor/Season {season}/E{episode:03}.mkv")
            })
            .collect();
        self.add_episodes(&episodes.iter().map(String::as_str).collect::<Vec<_>>());

        let library = saved_library(&self.store).unwrap().unwrap();
        let mut videos: Vec<_> = library.movies.iter().map(|it| movie(&it.title)).collect();
        for (id, movie) in (1..).zip(&library.movies) {
            self.match_to(TitleKind::Movie, &movie.title, id, MatchState::Sure);
        }
        self.match_to(TitleKind::Series, "Harbor", 7, MatchState::Sure);
        for season in &library.series[0].seasons {
            let episodes = season.episodes.iter();
            videos.extend(episodes.map(|it| episode("Harbor", season.number, it.first)));
        }
        assert_eq!(videos.len(), 2_650);
        self.store
            .change_watches(&videos, now, &|watch, now| watch.marked(true, now))
            .unwrap();
    }

    /// As when the TMDB key is removed.
    pub fn forget_tmdb(&mut self) {
        self.store.forget_all_but_choices().unwrap();
    }

    pub fn play(&mut self, video: &VideoKey, second: u64, now: i64) {
        play(&mut self.store, video, second, now);
    }

    pub fn mark(&mut self, video: &VideoKey, watched: bool, now: i64) {
        let library = saved_library(&self.store).unwrap().unwrap();
        let knowledge = self.store.catalog().unwrap().knowledge();
        let progress = self.store.progress().unwrap();
        let (_, same) = join_same_titles(library.clone(), &knowledge, &progress);
        let shown = same.shown_video(video);
        set_watched(&mut self.store, &library, &same, &[shown], watched, now).unwrap();
    }

    /// As the screens show it.
    pub fn watch(&self, video: &VideoKey) -> Watch {
        let library = saved_library(&self.store).unwrap().unwrap();
        let knowledge = self.store.catalog().unwrap().knowledge();
        let progress = self.store.progress().unwrap();
        let (_, same) = join_same_titles(library, &knowledge, &progress);
        progress.joined(&same).about(&same.shown_video(video))
    }

    /// Whether it is watched, and the second.
    pub fn known(&self, video: &VideoKey) -> (bool, Option<u64>) {
        let watch = self.watch(video);
        let second = watch.position.map(|position| position.elapsed().as_secs());
        (watch.watched, second)
    }

    pub fn try_sync(&mut self, account: &dyn Account, now: i64) -> SyncEnd {
        sync(
            account,
            &mut self.store,
            self.sign_in.clone().unwrap(),
            self.visit,
            &mut |_| {},
            &|| now,
        )
    }

    /// Syncs, and says whether something changed here.
    pub fn sync(&mut self, now: i64) -> bool {
        let end = self.try_sync(&self.trackit(), now);
        end.result.unwrap();
        end.has_changed_here
    }

    pub fn sync_with_trouble(&mut self, now: i64) -> SyncError {
        self.try_sync(&self.trackit(), now).result.unwrap_err()
    }

    pub fn trackit(&self) -> TrackIt {
        TrackIt::new(&self.address)
    }

    pub fn synced_at(&self) -> Option<i64> {
        self.store.account().unwrap().unwrap().synced_at
    }
}

pub fn play(store: &mut SqliteStore, video: &VideoKey, second: u64, now: i64) {
    let position =
        PlaybackPosition::new(Duration::from_secs(second), Duration::from_secs(100)).unwrap();
    store
        .change_watches(std::slice::from_ref(video), now, &|watch, now| {
            watch.reached(position, "a copy.mkv", now)
        })
        .unwrap();
}

pub fn movie(name: &str) -> VideoKey {
    VideoKey {
        title: TitleKey::new(TitleKind::Movie, name, None),
        episode: None,
    }
}

pub fn episode(name: &str, season: u16, episode: u16) -> VideoKey {
    VideoKey {
        title: TitleKey::new(TitleKind::Series, name, None),
        episode: Some(EpisodePlace { season, episode }),
    }
}
