//! Posters as real files in a real folder.

use std::collections::HashSet;
use std::{fs, thread};

use forgaya_actions::PosterFolder;
use forgaya_store::PosterFiles;

fn names(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn a_saved_poster_is_there_with_its_picture() {
    let disk = tempfile::tempdir().unwrap();
    let folder = disk.path().join("deep/posters");
    let posters = PosterFiles::new(folder.clone());
    assert!(!posters.has("/a.jpg"));

    posters.save("/a.jpg", b"old").unwrap();
    posters.save("/a.jpg", b"new").unwrap();

    assert!(posters.has("/a.jpg"));
    assert_eq!(fs::read(folder.join("a.jpg")).unwrap(), b"new");
    assert_eq!(names(&folder), ["a.jpg"]);
}

// The search of the viewer and the matching may want the same one.
#[test]
fn one_poster_can_be_saved_by_many_at_the_same_time() {
    let disk = tempfile::tempdir().unwrap();
    let posters = PosterFiles::new(disk.path().to_owned());
    let picture = vec![7; 200_000];

    thread::scope(|scope| {
        for number in 0..8 {
            let (posters, picture, folder) = (&posters, &picture, disk.path());
            scope.spawn(move || {
                for _ in 0..50 {
                    let name = if number % 2 == 0 { "/a.jpg" } else { "/a.png" };
                    posters.save(name, picture).unwrap();
                    let there = fs::read(folder.join(&name[1..])).unwrap();
                    assert_eq!(there.len(), picture.len());
                }
            });
        }
    });

    assert_eq!(names(disk.path()), ["a.jpg", "a.png"]);
}

// A power cut can leave a file with nothing in it.
#[test]
fn an_empty_file_is_no_poster() {
    let disk = tempfile::tempdir().unwrap();
    let posters = PosterFiles::new(disk.path().to_owned());
    fs::write(disk.path().join("a.jpg"), "").unwrap();

    assert!(!posters.has("/a.jpg"));
}

#[test]
fn a_name_that_leads_out_of_the_folder_is_refused() {
    let disk = tempfile::tempdir().unwrap();
    let posters = PosterFiles::new(disk.path().join("posters"));
    fs::write(disk.path().join("secret.jpg"), "secret").unwrap();

    for name in ["/../secret.jpg", "../secret.jpg", "/..", ""] {
        assert!(!posters.has(name), "{name}");
        assert!(posters.save(name, b"changed").is_err(), "{name}");
    }
    assert_eq!(fs::read(disk.path().join("secret.jpg")).unwrap(), b"secret");
}

#[test]
fn posters_that_nothing_shows_are_removed() {
    let disk = tempfile::tempdir().unwrap();
    let posters = PosterFiles::new(disk.path().to_owned());
    for name in ["/a.jpg", "/b.jpg", "/c.png"] {
        posters.save(name, b"picture").unwrap();
    }

    posters
        .keep_only(&HashSet::from(["/b.jpg".to_owned()]))
        .unwrap();

    assert_eq!(names(disk.path()), ["b.jpg"]);
    PosterFiles::new(disk.path().join("nowhere"))
        .keep_only(&HashSet::new())
        .unwrap();
}
