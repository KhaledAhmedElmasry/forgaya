//! Posters as real files in a real folder.

use std::collections::HashSet;
use std::fs;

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
