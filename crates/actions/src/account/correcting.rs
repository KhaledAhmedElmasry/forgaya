use forgaya_core::{
    AccountTitle, EpisodePlace, JoinedTitle, Moment, PlaceToSend, RememberedTitle, Standing,
    TitleHere, TitleKind, VideoToSend, join_title, take_back,
};

use super::TitleNumber;

/// What came out of joining a title that something here is not, as the viewer said.
pub(super) struct Corrected {
    pub(super) joined: JoinedTitle,
    /// The title itself has to go from the account too.
    pub(super) remove: bool,
    /// The account has nothing left of the mistake, or keeps the rest for the viewer.
    pub(super) is_done: bool,
}

/// Takes what this computer put in the account for the wrong title out of it again. What the
/// viewer did there on another way stays, and so does what other files `here` gave it.
pub(super) fn correct(
    number: TitleNumber,
    here: &TitleHere,
    remembered: Option<&RememberedTitle>,
    said: Option<&AccountTitle>,
    can_remove: bool,
    moment: Moment,
) -> Corrected {
    let (Some(said), Some(remembered)) = (said, remembered) else {
        // It is gone because this computer asked for it, maybe without hearing the answer. So
        // if the viewer picks it again after all, the marks may go there again.
        let removed = remembered.map(|_| RememberedTitle {
            standing: Standing::Removed { after: 0 },
            ..RememberedTitle::default()
        });
        let mut joined = join_title(here, removed.as_ref(), said, moment);
        joined.remember = joined.remember.or(removed);
        return Corrected {
            joined,
            remove: false,
            is_done: true,
        };
    };

    let taken = take_back(here, remembered, said, moment);
    let mut joined = join_title(&taken.here, Some(remembered), Some(said), moment);
    let is_clean = joined.send.is_empty();
    let remove = taken.is_all_ours && can_remove;
    // After it was asked for, a title that is still there has something else in it, such as
    // a rating.
    let is_done = is_clean && (!taken.is_all_ours || (can_remove && moment.is_answer));
    if is_clean && remove && !is_done {
        joined.send.push(no_change(number));
    }
    Corrected {
        joined,
        remove,
        is_done,
    }
}

/// The website wants at least one video with a title.
fn no_change((kind, _): TitleNumber) -> VideoToSend {
    let first = EpisodePlace {
        season: 1,
        episode: 1,
    };
    VideoToSend {
        episode: (kind == TitleKind::Series).then_some(first),
        at: 0,
        watched: Some(false),
        place: PlaceToSend::Unchanged,
    }
}
