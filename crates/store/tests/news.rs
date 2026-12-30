//! New episodes that the account told of stay on the disk, until another account comes.

use forgaya_actions::{
    AccountStore, NewsStore, Notice, Notices, SavedNews, Switch, answer_joining, start_sign_in,
};
use forgaya_core::EpisodePlace;
use forgaya_store::SqliteStore;

fn news() -> SavedNews {
    let notice = Notice {
        id: "b".to_owned(),
        series: Some(202),
        title: "New Episode: Northern Lights".to_owned(),
        words: "Season 2, Episode 1 is now available.".to_owned(),
        episode: Some(EpisodePlace {
            season: 2,
            episode: 1,
        }),
        episode_name: Some("Quiet Water".to_owned()),
        is_read: false,
        made_at: 1_798_617_612_000,
    };
    let older = Notice {
        id: "a".to_owned(),
        series: None,
        title: "Welcome".to_owned(),
        words: String::new(),
        episode: None,
        episode_name: None,
        is_read: true,
        made_at: 5,
    };
    SavedNews {
        switches: Some(vec![
            Switch {
                series: 202,
                is_on: true,
                name: Some("Northern Lights".to_owned()),
            },
            Switch {
                series: 204,
                is_on: false,
                name: None,
            },
        ]),
        notices: Notices {
            unread: 70,
            newest: vec![notice, older],
        },
        told_until: Some(1_798_617_612_000),
    }
}

#[test]
fn the_news_are_there_after_the_app_was_closed() {
    let disk = tempfile::tempdir().unwrap();
    let open = || SqliteStore::open(&disk.path().join("forgaya.db")).unwrap();
    assert_eq!(open().news().unwrap(), SavedNews::default());

    open().save_news(&news()).unwrap();
    assert_eq!(open().news().unwrap(), news());

    // What is gone there is gone here too.
    let fewer = SavedNews {
        switches: None,
        notices: Notices::default(),
        ..news()
    };
    open().save_news(&fewer).unwrap();
    assert_eq!(open().news().unwrap(), fewer);
}

#[test]
fn another_account_has_its_own_news_but_the_choice_stays() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = SqliteStore::open(&disk.path().join("forgaya.db")).unwrap();
    start_sign_in(&mut store, "viewer@example.com", true).unwrap();
    assert!(store.shows_on_desktop().unwrap());
    store.show_on_desktop(false).unwrap();
    store.save_news(&news()).unwrap();

    start_sign_in(&mut store, "other@example.com", true).unwrap();
    assert_eq!(store.news().unwrap(), news());
    answer_joining(&mut store, false).unwrap();

    assert_eq!(store.account().unwrap().unwrap().email, "other@example.com");
    assert_eq!(store.news().unwrap(), SavedNews::default());
    assert!(!store.shows_on_desktop().unwrap());
}
