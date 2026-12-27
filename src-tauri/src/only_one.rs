//! Keeps one Forgaya open at a time.
//!
//! A Forgaya whose window was closed may still wait for VLC to end. A second one would
//! not know about that video, so it asks the first to show its window, and ends.
//!
//! The first one holds a lock on a file, which the system takes away when it ends, even
//! after a crash. It listens on a port of this computer, and writes that port in a file.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

/// The other one may just be opening or closing, so it gets this long to answer. The
/// first window after the computer started can take that long.
const PATIENCE: Duration = Duration::from_secs(15);
const TRY_AGAIN_AFTER: Duration = Duration::from_millis(100);
const ANSWER_WITHIN: Duration = Duration::from_secs(1);

// A web page can also send something to a port of this computer, but not these words
// without anything before them.
const PLEASE_SHOW: &[u8] = b"Forgaya, show your window\n";
const SHOWN: &[u8] = b"shown\n";

/// The right to be the one Forgaya that is open. It lasts as long as this is kept.
pub struct OnlyOne {
    _lock: File,
    listener: TcpListener,
}

pub enum Start {
    /// Another Forgaya is open, and now shows its window.
    OtherIsShown,
    /// This is the one. Without `OnlyOne` it could not make sure of that. Two at a time
    /// are still safe, because each change of the saved data is made as a whole.
    Go(Option<OnlyOne>),
}

/// `data` is the folder with the saved data.
pub fn start(data: &Path) -> Start {
    start_with(data, PATIENCE)
}

fn start_with(data: &Path, patience: Duration) -> Start {
    let begin = Instant::now();
    loop {
        match OnlyOne::become_it(data) {
            Ok(Some(only)) => return Start::Go(Some(only)),
            Ok(None) => {}
            Err(_) => return Start::Go(None),
        }
        if ask_to_show(data).is_ok() {
            return Start::OtherIsShown;
        }
        if begin.elapsed() >= patience {
            return Start::Go(None);
        }
        thread::sleep(TRY_AGAIN_AFTER);
    }
}

impl OnlyOne {
    /// The answer is `None` when another one is open.
    fn become_it(data: &Path) -> io::Result<Option<Self>> {
        fs::create_dir_all(data)?;
        // Windows may not let anyone empty a file that is locked, so it is only opened.
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(data.join("open.lock"))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => return Ok(None),
            Err(fs::TryLockError::Error(error)) => return Err(error),
        }

        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        fs::write(data.join("open.port"), port.to_string())?;
        Ok(Some(Self {
            _lock: lock,
            listener,
        }))
    }

    /// Calls `show` each time when Forgaya is opened again, on a thread of its own. It
    /// answers whether the window shows, and otherwise the other one asks again.
    pub fn when_opened_again(self, show: impl Fn() -> bool + Send + 'static) {
        thread::spawn(move || {
            // A thread keeps only what it names, and it has to keep the lock too.
            let Self { _lock, listener } = self;
            for stream in listener.incoming().flatten() {
                // If the other one is gone, there is nothing left to do for it.
                let _ = answer(stream, &show);
            }
        });
    }
}

fn answer(mut stream: TcpStream, show: &dyn Fn() -> bool) -> io::Result<()> {
    stream.set_read_timeout(Some(ANSWER_WITHIN))?;
    let mut words = [0; PLEASE_SHOW.len()];
    stream.read_exact(&mut words)?;
    if words == PLEASE_SHOW && show() {
        stream.write_all(SHOWN)?;
    }
    Ok(())
}

fn ask_to_show(data: &Path) -> io::Result<()> {
    let port = fs::read_to_string(data.join("open.port"))?;
    let port: u16 = port.trim().parse().map_err(io::Error::other)?;

    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&address, ANSWER_WITHIN)?;
    stream.set_read_timeout(Some(ANSWER_WITHIN))?;
    stream.write_all(PLEASE_SHOW)?;
    let mut answer = [0; SHOWN.len()];
    stream.read_exact(&mut answer)?;
    if answer == SHOWN {
        Ok(())
    } else {
        Err(io::ErrorKind::InvalidData.into())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    const SHORT: Duration = Duration::from_millis(300);

    fn first(data: &Path) -> OnlyOne {
        match start_with(data, SHORT) {
            Start::Go(Some(only)) => only,
            _ => panic!("nothing else is open"),
        }
    }

    /// Something that counts how often the window was shown.
    fn window(is_there: bool) -> (Arc<AtomicUsize>, impl Fn() -> bool + Send + 'static) {
        let shown = Arc::new(AtomicUsize::new(0));
        let show = Arc::clone(&shown);
        (shown, move || {
            show.fetch_add(1, Ordering::SeqCst);
            is_there
        })
    }

    #[test]
    fn opening_it_again_shows_the_one_that_is_open() {
        let data = tempfile::tempdir().unwrap();
        let (shown, show) = window(true);
        first(data.path()).when_opened_again(show);

        for times in 1..=3 {
            assert!(matches!(
                start_with(data.path(), SHORT),
                Start::OtherIsShown
            ));
            assert_eq!(shown.load(Ordering::SeqCst), times);
        }
    }

    #[test]
    fn it_takes_over_when_the_one_that_was_open_has_just_ended() {
        let data = tempfile::tempdir().unwrap();
        let ending = first(data.path());

        thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(SHORT / 2);
                drop(ending);
            });
            assert!(matches!(
                start_with(data.path(), SHORT * 20),
                Start::Go(Some(_))
            ));
        });
    }

    #[test]
    fn it_opens_all_the_same_when_the_other_one_can_not_show_itself() {
        let data = tempfile::tempdir().unwrap();
        let (shown, show) = window(false);
        first(data.path()).when_opened_again(show);

        assert!(matches!(start_with(data.path(), SHORT), Start::Go(None)));
        assert!(shown.load(Ordering::SeqCst) > 1);
    }

    #[test]
    fn a_web_page_can_not_make_the_window_show() {
        let data = tempfile::tempdir().unwrap();
        let (shown, show) = window(true);
        first(data.path()).when_opened_again(show);
        let port: u16 = fs::read_to_string(data.path().join("open.port"))
            .unwrap()
            .parse()
            .unwrap();

        let mut page = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        page.write_all(b"POST / HTTP/1.1\r\n\r\n").unwrap();
        page.write_all(PLEASE_SHOW).unwrap();
        let mut answer = Vec::new();
        // The other side may end it before it has read everything.
        let _ = page.read_to_end(&mut answer);

        assert_eq!(answer, b"");
        assert_eq!(shown.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn two_folders_of_data_are_two_apps() {
        let (one, two) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let _one = first(one.path());

        assert!(matches!(start_with(two.path(), SHORT), Start::Go(Some(_))));
    }
}
