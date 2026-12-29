use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::{
    AccountPlace, AccountTitle, AccountVideo, JoinedTitle, Moment, PlaceToSend, RememberedTitle,
    RememberedVideo, SentMark, Standing, TitleHere, VideoHere, VideoToSend,
};
use crate::{EpisodePlace, PlaybackPosition, Watch};

type Video = Option<EpisodePlace>;

/// A title that changed this soon after a place was saved in it, changed because of it.
const SAVED_WITH_THE_PLACE: i64 = 5 * 60;

/// Joins what is known here about one title with what the account says now. `said` is
/// `None` when the account does not have it.
///
/// Doing it again changes nothing, whether the first time was saved, sent, answered or
/// none of these.
#[must_use]
pub fn join_title(
    here: &TitleHere,
    remembered: Option<&RememberedTitle>,
    said: Option<&AccountTitle>,
    moment: Moment,
) -> JoinedTitle {
    let untouched = Watch::default();
    let nothing = RememberedTitle::default();
    let mut joining = Joining::new(here, remembered.unwrap_or(&nothing), moment);

    let after = match said {
        Some(said) => joining.there(said, &untouched),
        None => joining.not_there(),
    };
    JoinedTitle {
        remember: after
            .remember
            .filter(|new| Some(new) != remembered && *new != nothing),
        ..after
    }
}

/// What is left of a title after a file here turned out to be another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakenBack {
    /// As if the viewer had just undone here what this computer put in the account.
    pub here: TitleHere,
    /// The account has the title only because of this computer, and nothing in it is from
    /// anyone else or from another file here.
    pub is_all_ours: bool,
}

/// Prepares a title that the viewer corrected for [`join_title`].
#[must_use]
pub fn take_back(
    here: &TitleHere,
    remembered: &RememberedTitle,
    said: &AccountTitle,
    moment: Moment,
) -> TakenBack {
    let joining = Joining::new(here, remembered, moment);
    let is_new = joining.is_new(said);
    let is_known_here = |video: &Video| {
        let mut files = joining.files.iter();
        files.any(|file| file.is_touched() && file.holds().any(|held| held == *video))
    };

    let mut left = here.clone();
    let mut is_all_ours = joining.is_added_here(is_new);
    for (video, known) in &said.videos {
        if is_known_here(video) {
            is_all_ours = false;
            continue;
        }
        let is_our_mark = joining.is_marked_here(*video, said, is_new);
        let is_our_place = joining.is_placed_here(*video, said, is_new);
        is_all_ours &= (is_our_mark || !known.watched) && (is_our_place || known.place.is_none());
        if !is_our_mark && !is_our_place {
            continue;
        }

        let seen_at = remembered.videos.get(video).map_or(0, |seen| seen.seen_at);
        let undone_at = moment.now.max(seen_at + 1);
        let watch = Watch {
            watched: known.watched && !is_our_mark,
            position: known
                .place
                .filter(|_| !is_our_place)
                .map(|place| place.position),
            changed_at: undone_at,
            unmarked_at: is_our_mark.then_some(undone_at),
            ..Watch::default()
        };
        let last = video.map_or(0, |place| place.episode);
        left.insert(*video, VideoHere { watch, last });
    }
    TakenBack {
        here: left,
        is_all_ours,
    }
}

/// One file here, or an episode without one.
#[derive(Clone, Copy)]
struct File<'a> {
    first: Video,
    last: u16,
    watch: &'a Watch,
}

struct Joining<'a> {
    files: Vec<File<'a>>,
    remembered: &'a RememberedTitle,
    moment: Moment,
}

/// What both sides had, the last time that they were the same.
#[derive(Clone, Copy, Default)]
struct Base {
    watched: bool,
    place: Option<AccountPlace>,
    seen_at: i64,
}

/// One movie or episode, after both sides were joined.
struct Joined {
    said: AccountVideo,
    base: Option<Base>,
    watched: bool,
    place: Place,
    to_send: VideoToSend,
    sent: Option<SentMark>,
    marked_here: bool,
    placed_here: bool,
}

/// Where to go on after both sides were joined.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// As it is here, since this time.
    Here(Option<PlaybackPosition>, i64),
    There(Option<AccountPlace>),
}

/// The place that a file here gives to a video.
#[derive(Clone, Copy)]
struct PlaceHere {
    position: Option<PlaybackPosition>,
    at: i64,
    watched: bool,
    may_send: bool,
}

impl File<'_> {
    /// The movie, or the episodes that are in this file.
    fn holds(&self) -> impl Iterator<Item = Video> + use<> {
        let first = self.first;
        let numbers = first.map_or(0..=0, |place| place.episode..=self.last.max(place.episode));
        numbers.map(move |episode| first.map(|place| EpisodePlace { episode, ..place }))
    }

    fn position(&self) -> Option<PlaybackPosition> {
        self.watch.position.and_then(whole_seconds)
    }

    fn is_touched(&self) -> bool {
        self.watch.watched || self.position().is_some()
    }
}

impl<'a> Joining<'a> {
    fn new(here: &'a TitleHere, remembered: &'a RememberedTitle, moment: Moment) -> Self {
        let files = here.iter().map(|(first, video)| File {
            first: *first,
            last: video.last,
            watch: &video.watch,
        });
        Self {
            files: files.collect(),
            remembered,
            moment,
        }
    }

    /// The account does not have the title: it never had it, or the viewer removed it.
    fn not_there(&self) -> JoinedTitle {
        let is_wanted = self
            .files
            .iter()
            .any(|file| match self.remembered.standing {
                Standing::Sent => file.is_touched() && self.may_send(file),
                Standing::There => self.has_news(file) && self.may_send(file),
                Standing::Removed { after } => {
                    file.is_touched() && file.watch.changed_at > after && self.may_send(file)
                }
            });
        let mut remember = self.remembered.clone();
        if !is_wanted {
            if remember.standing == Standing::There {
                remember.standing = Standing::Removed {
                    after: self.moment.newest,
                };
            }
            return JoinedTitle {
                remember: Some(remember),
                ..JoinedTitle::default()
            };
        }

        let mut send: BTreeMap<Video, VideoToSend> = BTreeMap::new();
        for file in &self.files {
            if !file.is_touched() {
                continue;
            }
            for video in file.holds().filter(|video| self.may_send_one(file, *video)) {
                let marks = send.entry(video).or_insert(nothing_to_send(video));
                marks.at = marks.at.max(file.watch.changed_at);
                if file.watch.watched {
                    marks.watched = Some(true);
                }
                if let Some(position) = file.position().filter(|_| video == file.first) {
                    marks.place = PlaceToSend::At(position);
                }
            }
        }
        let send: Vec<_> = send.into_values().filter(has_something).collect();
        for sent in &send {
            let video = remember.videos.entry(sent.episode).or_default();
            video.sent = sent.watched.map(|watched| SentMark {
                watched,
                at: sent.at,
            });
            video.sent_place = time_of_place(sent);
        }
        JoinedTitle {
            here: Vec::new(),
            send,
            remember: Some(remember),
        }
    }

    /// Whether the viewer watched something in it that the account does not know of.
    fn has_news(&self, file: &File) -> bool {
        let is_new_mark = file.watch.watched
            && file.holds().any(|video| {
                let known = self.remembered.videos.get(&video);
                known.is_none_or(|known| !known.said.watched)
            });
        let base = self.base(file.first, AccountVideo::default(), false);
        let position = file.position();

        is_new_mark
            || (position.is_some() && is_changed_here(position, file.watch.changed_at, base))
    }

    fn there(&mut self, said: &AccountTitle, untouched: &'a Watch) -> JoinedTitle {
        self.add_episodes_without_a_file(said, untouched);
        let is_new = self.is_new(said);

        let mut files_of: BTreeMap<Video, Vec<File>> = BTreeMap::new();
        for file in &self.files {
            for video in file.holds() {
                files_of.entry(video).or_default().push(*file);
            }
        }
        let bases: BTreeMap<_, _> = files_of
            .keys()
            .map(|video| {
                let said = said.videos.get(video).copied().unwrap_or_default();
                (*video, self.base(*video, said, is_new))
            })
            .collect();
        let joined: BTreeMap<_, _> = files_of
            .iter()
            .map(|(video, files)| {
                let joined = Joined {
                    marked_here: self.is_marked_here(*video, said, is_new),
                    placed_here: self.is_placed_here(*video, said, is_new),
                    ..self.join_video(*video, files, &bases, said)
                };
                (*video, joined)
            })
            .collect();

        let mut times: BTreeMap<Video, i64> = BTreeMap::new();
        let mut here = Vec::new();
        for file in &self.files {
            let changed = self.new_watch(file, &joined, said);
            for video in file.holds() {
                let time = times.entry(video).or_default();
                *time = (*time).max(changed.as_ref().unwrap_or(file.watch).changed_at);
            }
            here.extend(changed.map(|watch| (file.first, watch)));
        }

        JoinedTitle {
            here,
            send: joined
                .values()
                .map(|joined| joined.to_send)
                .filter(has_something)
                .collect(),
            remember: Some(RememberedTitle {
                standing: Standing::There,
                added_at: said.added_at.or(self.remembered.added_at),
                added_here: self.is_added_here(is_new),
                videos: joined
                    .iter()
                    .map(|(video, joined)| (*video, joined.remembered(times[video])))
                    .filter(|(_, video)| {
                        video.said != AccountVideo::default()
                            || video.sent.is_some()
                            || video.sent_place.is_some()
                    })
                    .collect(),
            }),
        }
    }

    /// They are remembered here too, so they are right when a file comes.
    fn add_episodes_without_a_file(&mut self, said: &AccountTitle, untouched: &'a Watch) {
        let mut missing: BTreeSet<Video> = said
            .videos
            .keys()
            .chain(self.remembered.videos.keys())
            .copied()
            .collect();
        for file in &self.files {
            for video in file.holds() {
                missing.remove(&video);
            }
        }
        self.files.extend(missing.into_iter().map(|first| File {
            first,
            last: 0,
            watch: untouched,
        }));
    }

    /// Whether the account has the title anew, so that nothing remembered counts.
    fn is_new(&self, said: &AccountTitle) -> bool {
        let was_added_again = said
            .added_at
            .zip(self.remembered.added_at)
            .is_some_and(|(now, before)| now > before);
        // The account had these marks a moment ago, and nobody asked it to take them
        // away. So the title was removed, and sending the rest made it again.
        let was_made_again = self.moment.is_answer
            && self.remembered.videos.iter().any(|(video, known)| {
                let is_watched = said.videos.get(video).is_some_and(|said| said.watched);
                known.said.watched && known.sent.is_none() && !is_watched
            });
        self.remembered.standing != Standing::There || was_added_again || was_made_again
    }

    /// Whether the account has the title only because it was sent from here.
    fn is_added_here(&self, is_new: bool) -> bool {
        let RememberedTitle {
            standing,
            added_here,
            videos,
            ..
        } = self.remembered;
        match standing {
            Standing::There if !is_new => *added_here,
            Standing::Sent => !videos.is_empty(),
            // Only the answer to what was just sent says that this did it.
            Standing::There | Standing::Removed { .. } => self.moment.is_answer,
        }
    }

    fn is_marked_here(&self, video: Video, title: &AccountTitle, is_new: bool) -> bool {
        let is_watched = title.videos.get(&video).is_some_and(|said| said.watched);
        let known = self.remembered.videos.get(&video);
        is_watched
            && known.is_some_and(|known| {
                if known.said.watched && !is_new {
                    known.marked_here
                } else {
                    known.sent.is_some_and(|sent| sent.watched)
                }
            })
    }

    fn is_placed_here(&self, video: Video, title: &AccountTitle, is_new: bool) -> bool {
        let place = title.videos.get(&video).and_then(|said| said.place);
        let known = self.remembered.videos.get(&video);
        place.zip(known).is_some_and(|(place, known)| {
            if known.said.place == Some(place) && !is_new {
                known.placed_here
            } else {
                known.sent_place == Some(place.at)
            }
        })
    }

    /// It is `None` when both sides are joined for the first time.
    fn base(&self, video: Video, said: AccountVideo, is_new: bool) -> Option<Base> {
        let base = self.base_of_mark(video, said, is_new);
        let known = self.remembered.videos.get(&video);
        // If the account has the place that was sent, that has arrived too.
        let sent_place = known.and_then(|known| known.sent_place);
        match said.place.filter(|place| sent_place == Some(place.at)) {
            Some(place) => {
                let base = base.unwrap_or_default();
                Some(Base {
                    place: Some(place),
                    seen_at: base.seen_at.max(place.at),
                    ..base
                })
            }
            None => base,
        }
    }

    fn base_of_mark(&self, video: Video, said: AccountVideo, is_new: bool) -> Option<Base> {
        let known = self.remembered.videos.get(&video);
        let place = known.and_then(|known| known.said.place);

        // If the account has the mark that was sent, that has arrived.
        let arrived = known
            .and_then(|known| known.sent)
            .filter(|sent| sent.watched == said.watched);
        if let Some(sent) = arrived {
            return Some(Base {
                watched: sent.watched,
                place,
                seen_at: sent.at,
            });
        }
        (!is_new).then(|| {
            known.map_or_else(Base::default, |known| Base {
                watched: known.said.watched,
                place,
                seen_at: known.seen_at,
            })
        })
    }

    fn join_video(
        &self,
        video: Video,
        files: &[File],
        bases: &BTreeMap<Video, Option<Base>>,
        title: &AccountTitle,
    ) -> Joined {
        let said = title.videos.get(&video).copied().unwrap_or_default();
        let base = bases[&video];

        let watched_here = |file: &&File| file.watch.watched;
        let is_unmarked = |file: &&File| is_unmarked(file, bases);
        let watched = if base.is_some_and(|base| base.watched) {
            said.watched && !files.iter().any(|file| is_unmarked(&file))
        } else {
            said.watched || files.iter().any(|file| watched_here(&file))
        };
        let marked_at = files
            .iter()
            .filter(|file| {
                if watched {
                    watched_here(file)
                } else {
                    is_unmarked(file)
                }
            })
            .filter(|file| self.may_send_one(file, video))
            .map(|file| file.watch.changed_at)
            .max()
            .filter(|_| watched != said.watched);

        let place_here = self.place_here(video, files, base);
        let place = place_here.map_or(Place::There(said.place), |here| {
            join_place(here, base, said.watched, said.place, title.changed_at)
        });

        let mut to_send = VideoToSend {
            at: marked_at.unwrap_or(0),
            watched: marked_at.map(|_| watched),
            ..nothing_to_send(video)
        };
        // A mark takes the place away there, if that does not come with it.
        let would_go = to_send.watched == Some(true) && place.position().is_some();
        if would_go || place.position() != position_of(said.place) {
            let sent_at = match place {
                Place::Here(..) => place_here.filter(|here| here.may_send).map(|here| here.at),
                Place::There(_) => Some(0),
            };
            if let Some(at) = sent_at {
                to_send.at = to_send.at.max(at);
                to_send.place = place
                    .position()
                    .map_or(PlaceToSend::Nowhere, PlaceToSend::At);
            }
        }
        // It is about the place that the account has now, so it can not be older.
        to_send.at = to_send.at.max(said.place.map_or(0, |place| place.at));

        Joined {
            said,
            base,
            watched,
            place,
            to_send,
            sent: marked_at.map(|at| SentMark { watched, at }),
            marked_here: false,
            placed_here: false,
        }
    }

    /// A file with several episodes has one place, which goes to the first of them. When
    /// it is finished, that counts for the others too.
    fn place_here(&self, video: Video, files: &[File], base: Option<Base>) -> Option<PlaceHere> {
        let is_known = |at| base.is_some_and(|base| base.watched && at <= base.seen_at);

        files
            .iter()
            .filter(|file| {
                let is_first = file.first == video && file.watch.changed_at > 0;
                let is_finished = file.watch.watched && file.position().is_none();
                is_first || (is_finished && !is_known(file.watch.changed_at))
            })
            .map(|file| PlaceHere {
                position: file.position(),
                at: file.watch.changed_at,
                watched: file.watch.watched,
                may_send: self.may_send_one(file, video),
            })
            .max_by_key(|here| here.at)
    }

    fn may_send(&self, file: &File) -> bool {
        file.holds().any(|video| self.may_send_one(file, video))
    }

    /// What was done for another account is not for this one, unless this one said it too.
    fn may_send_one(&self, file: &File, video: Video) -> bool {
        file.watch.changed_at > self.moment.starts_at
            || self
                .remembered
                .videos
                .get(&video)
                .is_some_and(|known| known.said != AccountVideo::default())
    }

    /// How a file is now, if that is different.
    fn new_watch(
        &self,
        file: &File,
        joined: &BTreeMap<Video, Joined>,
        said: &AccountTitle,
    ) -> Option<Watch> {
        let watched = file.holds().all(|video| joined[&video].watched);
        let place = joined[&file.first].place;
        let is_same_place = place.position() == file.position();
        if watched == file.watch.watched && is_same_place {
            return None;
        }

        let (position, time) = match place {
            Place::There(Some(place)) if !is_same_place => (Some(place.position), place.at),
            _ if is_same_place && file.position().is_some() => {
                (file.watch.position, file.watch.changed_at)
            }
            Place::Here(_, at) => (None, at),
            Place::There(_) => (None, marked_at(said, file.first)),
        };
        let changed_at = time.clamp(1, self.moment.now.max(1));
        // The account has a place only for what was played, here or on another computer.
        let is_played_there = position.is_some() && !is_same_place;
        Some(Watch {
            watched,
            position,
            version: file.watch.version.clone(),
            changed_at,
            played_at: file
                .watch
                .played_at
                .max(is_played_there.then_some(changed_at)),
            unmarked_at: file.watch.unmarked_at.filter(|_| !watched),
        })
    }
}

impl Joined {
    fn remembered(&self, newest: i64) -> RememberedVideo {
        let is_same = self.watched == self.said.watched
            && self.place.position() == position_of(self.said.place);
        RememberedVideo {
            said: self.said,
            seen_at: if is_same {
                newest
            } else {
                self.base.map_or(0, |base| base.seen_at)
            },
            sent: self.sent,
            sent_place: time_of_place(&self.to_send),
            marked_here: self.marked_here,
            placed_here: self.placed_here,
        }
    }
}

impl Place {
    fn position(self) -> Option<PlaybackPosition> {
        match self {
            Self::Here(position, _) => position,
            Self::There(place) => position_of(place),
        }
    }
}

/// Whether the viewer took the mark away here. It is not enough that there is none: a name
/// that had it can have left the title, and that says nothing about what was watched.
fn is_unmarked(file: &File, bases: &BTreeMap<Video, Option<Base>>) -> bool {
    let is_new = |unmarked_at| {
        file.holds().all(|video| {
            bases[&video].is_some_and(|base| base.watched && unmarked_at > base.seen_at)
        })
    };
    !file.watch.watched && file.watch.unmarked_at.is_some_and(is_new)
}

/// The newest place wins, if both sides have a new one.
fn join_place(
    here: PlaceHere,
    base: Option<Base>,
    is_watched_there: bool,
    there: Option<AccountPlace>,
    changed_there_at: i64,
) -> Place {
    if here.position == position_of(there) {
        return Place::There(there);
    }

    let there_at = there.map(|place| place.at);
    let is_ours = match base {
        None if here.position.is_none() && !here.watched => false,
        None => {
            let finished_at = is_watched_there.then_some(changed_there_at);
            there_at
                .or(finished_at)
                .is_none_or(|there_at| here.at > there_at)
        }
        Some(base) => {
            is_changed_here(here.position, here.at, Some(base))
                && (position_of(base.place) == position_of(there)
                    || here.at > there_at.unwrap_or(changed_there_at))
        }
    };
    if is_ours {
        Place::Here(here.position, here.at)
    } else {
        Place::There(there)
    }
}

fn is_changed_here(position: Option<PlaybackPosition>, at: i64, base: Option<Base>) -> bool {
    let base = base.unwrap_or_default();
    let is_later = base.place.is_some_and(|place| at > place.at);

    position != position_of(base.place) && (at > base.seen_at || (position.is_some() && is_later))
}

/// When a video was marked in the account, which says that only for the whole title. If the
/// place of another video was saved then, that stays the last thing that was played.
fn marked_at(said: &AccountTitle, marked: Video) -> i64 {
    let others = said.videos.iter().filter(|(video, _)| **video != marked);
    others
        .filter_map(|(_, video)| video.place)
        .map(|place| place.at)
        .max()
        .filter(|at| said.changed_at <= at.saturating_add(SAVED_WITH_THE_PLACE))
        .map_or(said.changed_at, |at| {
            said.changed_at.min(at.saturating_sub(1))
        })
}

fn position_of(place: Option<AccountPlace>) -> Option<PlaybackPosition> {
    place.and_then(|place| whole_seconds(place.position))
}

/// The account knows only whole seconds, and none of them is the very beginning.
fn whole_seconds(position: PlaybackPosition) -> Option<PlaybackPosition> {
    let elapsed = Duration::from_secs(position.elapsed().as_secs());
    let length = Duration::from_secs(position.length().as_secs());
    PlaybackPosition::new(elapsed, length).filter(|_| !elapsed.is_zero())
}

fn nothing_to_send(episode: Video) -> VideoToSend {
    VideoToSend {
        episode,
        at: 0,
        watched: None,
        place: PlaceToSend::Unchanged,
    }
}

fn time_of_place(sent: &VideoToSend) -> Option<i64> {
    matches!(sent.place, PlaceToSend::At(_)).then_some(sent.at)
}

fn has_something(video: &VideoToSend) -> bool {
    video.watched.is_some() || video.place != PlaceToSend::Unchanged
}
