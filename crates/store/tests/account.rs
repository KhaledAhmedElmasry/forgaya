//! Who is signed in, and what the account said last, stay on the disk.

use std::path::Path;
use std::time::Duration;

use forgaya_actions::{
    AccountStore, JoinedChanges, ProgressStore, SavedAccount, Saving, WatchChange, answer_joining,
    end_sign_in, start_sign_in,
};
use forgaya_core::{
    AccountPlace, AccountVideo, EpisodePlace, PlaybackPosition, RememberedTitle, RememberedVideo,
    SentMark, Standing, TitleKey, TitleKind, VideoKey, Watch,
};
use forgaya_store::SqliteStore;

const EMAIL: &str = "viewer@example.com";
const OTHER: &str = "other@example.com";

fn open(folder: &Path) -> SqliteStore {
    SqliteStore::open(&folder.join("forgaya.db")).unwrap()
}

fn boats() -> VideoKey {
    VideoKey {
        title: TitleKey::new(TitleKind::Movie, "Paper Boats", None),
        episode: None,
    }
}

fn watched_at(changed_at: i64) -> Watch {
    Watch::default().marked(true, changed_at)
}

/// A series with something in every field.
fn remembered(standing: Standing) -> RememberedTitle {
    let position = PlaybackPosition::new(Duration::from_secs(61), Duration::from_mins(45));
    let video = RememberedVideo {
        said: AccountVideo {
            watched: false,
            place: Some(AccountPlace {
                position: position.unwrap(),
                at: 1_798_299_990,
            }),
        },
        seen_at: 1_798_299_000,
        sent: Some(SentMark {
            watched: true,
            at: 1_798_299_999,
        }),
    };
    let special = Some(EpisodePlace {
        season: 0,
        episode: 0,
    });
    RememberedTitle {
        standing,
        added_at: Some(1_798_000_000),
        videos: [(None, video), (special, RememberedVideo::default())].into(),
    }
}

fn changes(visit: i64) -> JoinedChanges {
    JoinedChanges {
        visit,
        watches: vec![WatchChange {
            video: boats(),
            before: Watch::default(),
            after: watched_at(5),
        }],
        remembered: vec![
            ((TitleKind::Movie, 5), remembered(Standing::There)),
            (
                (TitleKind::Series, 5),
                remembered(Standing::Removed { after: 7 }),
            ),
            (
                (TitleKind::Series, 6),
                RememberedTitle {
                    added_at: None,
                    ..remembered(Standing::Sent)
                },
            ),
        ],
    }
}

#[test]
fn nobody_is_signed_in_at_first() {
    let disk = tempfile::tempdir().unwrap();

    assert_eq!(open(disk.path()).account().unwrap(), None);
}

#[test]
fn everything_about_the_account_is_still_there_after_closing_the_app() {
    let disk = tempfile::tempdir().unwrap();
    let account = {
        let mut store = open(disk.path());
        let account = start_sign_in(&mut store, " viewer@example.com ", true).unwrap();
        let changes = changes(account.visit);
        assert_eq!(store.save_joined(&changes).unwrap(), Saving::Done);
        account
    };

    let store = open(disk.path());
    assert_eq!(account.email, EMAIL);
    assert_eq!(store.account().unwrap(), Some(account));
    assert_eq!(
        store.remembered().unwrap(),
        changes(0).remembered.into_iter().collect()
    );
    assert_eq!(store.progress().unwrap().about(&boats()), watched_at(5));
}

#[test]
fn a_video_that_was_watched_meanwhile_is_left_alone_and_nothing_else_is_saved() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let visit = start_sign_in(&mut store, EMAIL, true).unwrap().visit;
    store
        .change_watches(&[boats()], 100, &|_, now| watched_at(now))
        .unwrap();

    assert_eq!(
        store.save_joined(&changes(visit)).unwrap(),
        Saving::ChangedMeanwhile
    );
    assert_eq!(store.progress().unwrap().about(&boats()), watched_at(100));
    assert!(store.remembered().unwrap().is_empty());
}

#[test]
fn a_sync_that_is_late_saves_nothing_after_signing_out_or_in_again() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let late = start_sign_in(&mut store, EMAIL, true).unwrap().visit;
    end_sign_in(&mut store, late, false).unwrap();
    assert_eq!(
        store.save_joined(&changes(late)).unwrap(),
        Saving::SignedOut
    );

    let now = start_sign_in(&mut store, EMAIL, true).unwrap();
    assert_eq!(
        store.save_joined(&changes(late)).unwrap(),
        Saving::SignedOut
    );
    // It can not sign out the new visit either.
    assert_eq!(end_sign_in(&mut store, late, true).unwrap(), now);
    assert!(store.progress().unwrap().videos.is_empty());
}

#[test]
fn the_same_account_goes_on_where_it_was() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let visit = start_sign_in(&mut store, EMAIL, true).unwrap().visit;
    store.save_joined(&changes(visit)).unwrap();
    let ended = end_sign_in(&mut store, visit, true).unwrap();
    assert!(!ended.is_signed_in && ended.has_ended);

    let again = start_sign_in(&mut store, "Viewer@Example.com", true).unwrap();

    assert!(again.is_signed_in && !again.has_ended);
    assert_eq!(again.joining, None);
    assert_eq!(store.remembered().unwrap().len(), 3);
}

#[test]
fn another_account_waits_for_the_answer_and_then_starts_anew() {
    for (add, starts_at) in [(true, 0), (false, 5)] {
        let disk = tempfile::tempdir().unwrap();
        let mut store = open(disk.path());
        let visit = start_sign_in(&mut store, EMAIL, true).unwrap().visit;
        store.save_joined(&changes(visit)).unwrap();
        end_sign_in(&mut store, visit, false).unwrap();

        let asked = start_sign_in(&mut store, OTHER, true).unwrap();
        assert_eq!(asked.joining.as_deref(), Some(OTHER));
        assert_eq!(asked.email, EMAIL);
        // Nothing is synced until then.
        assert_eq!(
            store.save_joined(&changes(asked.visit)).unwrap(),
            Saving::SignedOut
        );
        assert_eq!(store.remembered().unwrap().len(), 3);

        let answered = answer_joining(&mut store, add).unwrap();
        assert_eq!(
            answered,
            SavedAccount {
                email: OTHER.to_owned(),
                joining: None,
                starts_at,
                visit: asked.visit + 1,
                ..asked
            }
        );
        assert!(store.remembered().unwrap().is_empty());
        // Answering twice does nothing more.
        assert_eq!(answer_joining(&mut store, !add).unwrap(), answered);
    }
}

#[test]
fn signing_out_before_the_answer_leaves_the_first_account_as_it_was() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let visit = start_sign_in(&mut store, EMAIL, true).unwrap().visit;
    store.save_joined(&changes(visit)).unwrap();
    let other = start_sign_in(&mut store, OTHER, true).unwrap();

    end_sign_in(&mut store, other.visit, false).unwrap();
    let back = start_sign_in(&mut store, EMAIL, true).unwrap();

    assert_eq!(back.joining, None);
    assert_eq!(store.remembered().unwrap().len(), 3);
}

// One such number would otherwise stop every sync, because all is saved or nothing.
#[test]
fn a_place_that_no_video_has_is_saved_all_the_same() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let visit = start_sign_in(&mut store, EMAIL, true).unwrap().visit;
    let endless = Duration::from_secs(u64::MAX);
    let position = PlaybackPosition::new(endless, endless);
    let mut remembered = remembered(Standing::There);
    remembered.videos.get_mut(&None).unwrap().said.place = position.map(|position| AccountPlace {
        position,
        at: i64::MAX,
    });
    let changes = JoinedChanges {
        visit,
        watches: vec![WatchChange {
            video: boats(),
            before: Watch::default(),
            after: Watch {
                position,
                changed_at: 5,
                ..Watch::default()
            },
        }],
        remembered: vec![((TitleKind::Movie, 5), remembered)],
    };

    assert_eq!(store.save_joined(&changes).unwrap(), Saving::Done);

    assert_eq!(store.remembered().unwrap().len(), 1);
    let saved = store.progress().unwrap().about(&boats()).position;
    assert!(saved.unwrap().elapsed() > Duration::from_hours(1_000_000));
}
