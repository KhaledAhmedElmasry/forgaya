//! Keeps what was watched here and what an account elsewhere says about it the same.
//!
//! It remembers what the account said last. So it can tell what changed here from what
//! changed there, and nothing goes back and forth.

mod join;

use std::collections::BTreeMap;

pub use join::{TakenBack, join_title, take_back};

use crate::{EpisodePlace, PlaybackPosition, Watch};

/// Where the viewer stopped, and when. Times are in seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountPlace {
    pub position: PlaybackPosition,
    pub at: i64,
}

/// What the account says about a movie or an episode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AccountVideo {
    pub watched: bool,
    pub place: Option<AccountPlace>,
}

/// What the account says about a title. What it does not list was not watched. A movie is
/// under `None`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccountTitle {
    pub videos: BTreeMap<Option<EpisodePlace>, AccountVideo>,
    /// When it was added. If the viewer removes a title and adds it again, this is later than
    /// before. An older TrackIt does not say it.
    pub added_at: Option<i64>,
    pub changed_at: i64,
}

/// What Forgaya remembers of a title in the account.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RememberedTitle {
    pub standing: Standing,
    /// When the account got it, as far as the account said.
    pub added_at: Option<i64>,
    /// It was not in the account before this computer sent it.
    pub added_here: bool,
    pub videos: BTreeMap<Option<EpisodePlace>, RememberedVideo>,
}

/// Whether the account has a title.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Standing {
    /// It was sent, and the account did not answer yet.
    #[default]
    Sent,
    There,
    /// The viewer removed it from the account. `after` is the last thing they had done
    /// here by then.
    Removed {
        after: i64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RememberedVideo {
    /// What the account said last.
    pub said: AccountVideo,
    /// The last change here that the account knows of. What is newer is the viewer's own.
    pub seen_at: i64,
    /// The mark that was sent last. It may have arrived even if there was no answer.
    pub sent: Option<SentMark>,
    /// The time of the place that was sent last, in the same way.
    pub sent_place: Option<i64>,
    /// The account has the mark from this computer.
    pub marked_here: bool,
    /// The account has the place from this computer.
    pub placed_here: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SentMark {
    pub watched: bool,
    /// When it was made here.
    pub at: i64,
}

/// A movie or an episode as it is known here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoHere {
    pub watch: Watch,
    /// The last episode that its file holds. Most hold one, and then it is the same as
    /// the first.
    pub last: u16,
}

pub type TitleHere = BTreeMap<Option<EpisodePlace>, VideoHere>;

/// What the rules have to know about the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// It is never before `newest`, also when the clock was set back.
    pub now: i64,
    /// When the last thing was changed here, in any title.
    pub newest: i64,
    /// What was done here until then stays here, because it was done for another account.
    pub starts_at: i64,
    /// The account answers what was just sent, a moment after it said everything.
    pub is_answer: bool,
}

/// One movie or episode for the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoToSend {
    pub episode: Option<EpisodePlace>,
    pub at: i64,
    /// It is `None` when it stays as it is.
    pub watched: Option<bool>,
    pub place: PlaceToSend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceToSend {
    /// The account keeps what it has.
    Unchanged,
    /// The viewer finished it, or marked it as watched.
    Nowhere,
    At(PlaybackPosition),
}

/// What to do so that a title becomes the same on both sides.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JoinedTitle {
    /// What is new here.
    pub here: Vec<(Option<EpisodePlace>, Watch)>,
    pub send: Vec<VideoToSend>,
    /// It is `None` when what is remembered stays as it is.
    pub remember: Option<RememberedTitle>,
}
