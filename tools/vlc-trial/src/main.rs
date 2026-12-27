//! The window of the VLC trial. The user picks a video and follows the lines.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use forgaya_vlc::{VlcPlayer, find_vlc};
use forgaya_vlc_trial::{Report, Timing, run};

const RESULT_FILE: &str = "forgaya-vlc-trial-result.txt";
const TIMING: Timing = Timing {
    check_every: Duration::from_secs(1),
    give_up_after: Duration::from_secs(45),
};

fn main() {
    println!("Forgaya VLC trial {}\n", env!("CARGO_PKG_VERSION"));

    match trial() {
        Ok(result) => {
            println!("\n{result}");
            save(&result);
        }
        Err(reason) => println!("{reason}"),
    }

    println!("\nPress Enter to close this window.");
    let _ = io::stdin().read_line(&mut String::new());
}

fn trial() -> Result<String, &'static str> {
    let vlc = find_vlc()
        .ok_or("VLC was not found. Install it from videolan.org, then run this again.")?;
    println!("Found VLC: {}", vlc.display());

    println!("Pick a video of at least 2 minutes.\n");
    let video = pick_video().ok_or("No video was picked, so nothing was checked.")?;

    let report = run(&VlcPlayer::new(vlc.clone()), &video, TIMING, &mut |line| {
        println!("{line}");
    });

    Ok(describe(&report, &vlc.display().to_string()))
}

/// The result leaves out the name of the video, because it is meant to be shared.
fn describe(report: &Report, vlc: &str) -> String {
    format!(
        "Forgaya VLC trial {} on {}\nVLC: {vlc}\n\n{report}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
    )
}

fn save(result: &str) {
    let Some(file) = std::env::current_exe()
        .ok()
        .and_then(|program| Some(program.parent()?.join(RESULT_FILE)))
    else {
        return;
    };

    match fs::write(&file, result) {
        Ok(()) => println!("Saved in {}", file.display()),
        Err(error) => println!("The result could not be saved: {error}"),
    }
}

/// The video dropped on the program, or the one picked in a window.
fn pick_video() -> Option<PathBuf> {
    std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .or_else(ask_for_video)
}

#[cfg(windows)]
fn ask_for_video() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Pick a video for the Forgaya trial")
        .add_filter(
            "Videos",
            &["mkv", "mp4", "avi", "mov", "m4v", "wmv", "webm", "ts"],
        )
        .pick_file()
}

#[cfg(not(windows))]
fn ask_for_video() -> Option<PathBuf> {
    println!("Usage: forgaya-vlc-trial <video>");
    None
}
