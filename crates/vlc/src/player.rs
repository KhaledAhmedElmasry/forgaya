use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use base64::prelude::{BASE64_STANDARD, Engine as _};
use forgaya_actions::{PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession};
use ureq::Agent;

use crate::arguments::arguments;
use crate::endpoint::Endpoint;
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

        Ok(Box::new(VlcSession::new(
            window,
            &endpoint,
            Resume::at(request.start_at),
        )))
    }
}

/// One VLC window.
struct VlcSession {
    window: Child,
    agent: Agent,
    status_url: String,
    authorization: String,
    resume: Resume,
}

impl VlcSession {
    fn new(window: Child, endpoint: &Endpoint, resume: Resume) -> Self {
        // VLC is on this computer, so a proxy set for the internet must not be used.
        let agent = Agent::config_builder()
            .proxy(None)
            .timeout_global(Some(ANSWER_TIMEOUT))
            .build()
            .new_agent();

        // VLC wants an empty user name.
        let login = BASE64_STANDARD.encode(format!(":{}", endpoint.password));

        Self {
            window,
            agent,
            status_url: format!("http://127.0.0.1:{}/requests/status.json", endpoint.port),
            authorization: format!("Basic {login}"),
            resume,
        }
    }

    fn is_closed(&mut self) -> Result<bool, PlayerError> {
        self.window
            .try_wait()
            .map(|exit| exit.is_some())
            .map_err(PlayerError::LostContact)
    }
}

impl PlayerSession for VlcSession {
    fn status(&mut self) -> Result<PlaybackStatus, PlayerError> {
        if self.is_closed()? {
            return Ok(PlaybackStatus::Closed);
        }

        let answer = self
            .agent
            .get(&self.status_url)
            .header("Authorization", &self.authorization)
            .call()
            .and_then(|mut answer| answer.body_mut().read_to_string());

        match answer {
            Ok(answer) => status::parse(&answer).map(|status| self.resume.settle(status)),
            Err(ureq::Error::StatusCode(code)) => {
                Err(PlayerError::UnexpectedAnswer(format!("HTTP {code}")))
            }
            // VLC is still opening, or just closing. The next look will tell.
            Err(_) => Ok(PlaybackStatus::Loading),
        }
    }

    fn close(&mut self) -> Result<(), PlayerError> {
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
