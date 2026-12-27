//! Makes a large made-up library in a new folder and measures how fast Forgaya
//! reads it. It measures only Rust: the screens come on top.
//!
//! `cargo run --release -p forgaya-speed -- <new folder> [titles]`

mod made_up;

use std::error::Error;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{env, fs};

use forgaya_actions::{
    LibraryFolders, LibraryStore, MediaKind, check_library, choose_folders, saved_library,
};
use forgaya_folders::DiskFolders;
use forgaya_store::SqliteStore;

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let folder = PathBuf::from(arguments.next().ok_or("give a new folder to work in")?);
    let titles = arguments.next().map_or(Ok(2000), |titles| titles.parse())?;
    // It fails if the folder is there, so nobody's own files get mixed in.
    fs::create_dir(&folder)?;

    let media = folder.join("Media");
    made_up::make(&media, titles)?;
    let saved_in = folder.join("forgaya.db");
    let folders = LibraryFolders {
        main: media.clone(),
        movies: "Movies".to_owned(),
        series: "Series".to_owned(),
    };

    let mut store = SqliteStore::open(&saved_in)?;
    choose_folders(&folders, &DiskFolders, &mut store)?;
    let (first, check) = timed(|| check_library(&DiskFolders, &mut store))?;
    println!("{titles} titles, {} videos and subtitles", check.added);
    show("the first scan", first);

    let (again, check) = timed(|| check_library(&DiskFolders, &mut store))?;
    assert_eq!((check.added, check.changed, check.removed), (0, 0, 0));
    show("a check with nothing new", again);

    let one = store.files(MediaKind::Movies)?.remove(0);
    fs::remove_file(media.join("Movies").join(one.path))?;
    let (removed, check) = timed(|| check_library(&DiskFolders, &mut store))?;
    assert_eq!(check.removed, 1);
    show("a check with one file less", removed);
    drop(store);

    let (open, library) = timed(|| saved_library(&SqliteStore::open(&saved_in)?))?;
    let library = library.ok_or("the library was not saved")?;
    show("opening the saved library", open);
    println!(
        "it holds {} movies, {} series, and {} files it could not place",
        library.movies.len(),
        library.series.len(),
        library.unclear.len()
    );
    Ok(())
}

fn timed<T, E>(work: impl FnOnce() -> Result<T, E>) -> Result<(Duration, T), E> {
    let start = Instant::now();
    let result = work()?;
    Ok((start.elapsed(), result))
}

fn show(what: &str, took: Duration) {
    println!("{:>8.1} ms  {what}", took.as_secs_f64() * 1000.0);
}
