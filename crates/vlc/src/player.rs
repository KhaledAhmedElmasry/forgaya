use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use base64::prelude::{BASE64_STANDARD, Engine as _};
use forgaya_actions::{PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession};
use ureq::Agent;

use crate::arguments::arguments;
use crate::endpoint::Endpoint;
use crate::our_video::OurVideo;
use crate::resume::Resume;
use crate::status;

const ANSWER_TIMEOUT: Duration = Duration::from_secs(2);

/// Opens videos in VLC.
#[derive(Debug, Clone)]
pub struct VlcPlayer {
    program: PathBuf,
}

impl VlcPlayer {
    /// `program` is the full path of VLC, for example from [`crate::find_vlc`].
    #[must_use]
    pub fn new(program: PathBuf) -> Self {
        Self { program }
    }
}

impl Player for VlcPlayer {
    fn open(&self, request: &PlayRequest) -> Result<Box<dyn PlayerSession>, PlayerError> {
        let endpoint = Endpoint::create().map_err(PlayerError::CouldNotStart)?;
        let window = Command::new(&self.program)
            .args(arguments(request, &endpoint))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(PlayerError::CouldNotStart)?;

        Ok(Box::new(VlcSession::new(window, &endpoint, request)))
    }
}

/// VLC can need a moment to find the length, so it is asked this often first.
const LOOKS_FOR_A_LENGTH: u8 = 4;

/// VLC closes this soon after its first answer when it starts past the end of a video.
const AT_ONCE: Duration = Duration::from_secs(2);
/// It can also be gone before it was asked. But until then a virus scanner may have
/// looked at it for a while.
const SLOW_START: Duration = Duration::from_secs(20);

/// One VLC window.
struct VlcSession {
    window: Child,
    opened_at: Instant,
    answered_at: Option<Instant>,
    closed_at: Option<Instant>,
    agent: Agent,
    status_url: String,
    authorization: String,
    video: OurVideo,
    resume: Resume,
    looks_without_length: u8,
}

impl VlcSession {
    fn new(window: Child, endpoint: &Endpoint, request: &PlayRequest) -> Self {
        // VLC is on this computer, so a proxy set for the internet must not be used.
        let agent = Agent::config_builder()
            .proxy(None)
            .timeout_global(Some(ANSWER_TIMEOUT))
            .build()
            .new_agent();

        // VLC wants an empty user name.
        let login = BASE64_STANDARD.encode(format!(":{}", endpoint.password));
        let file_name = request.video.file_name().unwrap_or_default();

        Self {
            window,
            opened_at: Instant::now(),
            answered_at: None,
            closed_at: None,
            agent,
            status_url: format!("http://127.0.0.1:{}/requests/status.json", endpoint.port),
            authorization: format!("Basic {login}"),
            video: OurVideo::new(file_name.to_string_lossy().into_owned()),
            resume: Resume::at(request.start_at),
            looks_without_length: 0,
        }
    }

    fn is_closed(&mut self) -> Result<bool, PlayerError> {
        match self.window.try_wait().map_err(PlayerError::LostContact)? {
            Some(exit) if !exit.success() && self.answered_at.is_none() => {
                Err(PlayerError::ClosedEarly(exit.to_string()))
            }
            Some(_) => {
                self.closed_at.get_or_insert_with(Instant::now);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    fn ask(&self) -> Result<String, ureq::Error> {
        let mut answer = self
            .agent
            .get(&self.status_url)
            .header("Authorization", &self.authorization)
            .call()?;
        let answer = answer.body_mut().read_to_vec()?;
        // What a video says about itself is not always proper text.
        Ok(String::from_utf8_lossy(&answer).into_owned())
    }

    fn understand(&mut self, answer: &str) -> Result<PlaybackStatus, PlayerError> {
        let Some(heard) = status::parse(answer)? else {
            return Ok(PlaybackStatus::Loading);
        };
        if !self.video.is(heard.number, heard.file_name.as_deref()) {
            return Ok(PlaybackStatus::Loading);
        }

        if heard.status == PlaybackStatus::NoLength {
            self.looks_without_length = self.looks_without_length.saturating_add(1);
            if self.looks_without_length < LOOKS_FOR_A_LENGTH {
                return Ok(PlaybackStatus::Loading);
            }
        }
        Ok(self.resume.settle(heard.status))
    }
}

impl PlayerSession for VlcSession {
    fn status(&mut self) -> Result<PlaybackStatus, PlayerError> {
        if self.is_closed()? {
            return Ok(PlaybackStatus::Closed);
        }

        match self.ask() {
            Ok(answer) => {
                self.answered_at.get_or_insert_with(Instant::now);
                self.understand(&answer)
            }
            Err(ureq::Error::StatusCode(code)) => {
                Err(PlayerError::UnexpectedAnswer(format!("HTTP {code}")))
            }
            // VLC is still opening, or just closing. The next look will tell.
            Err(_) => Ok(PlaybackStatus::Loading),
        }
    }

    fn closed_at_once(&self) -> bool {
        let Some(closed_at) = self.closed_at else {
            return false;
        };
        match self.answered_at {
            Some(answered_at) => closed_at - answered_at < AT_ONCE,
            None => closed_at - self.opened_at < SLOW_START,
        }
    }

    fn close(&mut self) -> Result<(), PlayerError> {
        // From here on it is no surprise that VLC ends.
        self.answered_at.get_or_insert_with(Instant::now);
        if self.is_closed()? {
            return Ok(());
        }

        self.window
            .kill()
            .and_then(|()| self.window.wait())
            .map(drop)
            .map_err(PlayerError::LostContact)
    }
}
