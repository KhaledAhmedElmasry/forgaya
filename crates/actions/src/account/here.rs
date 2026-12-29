use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use forgaya_core::{
    AccountTitle, CatalogTitle, EpisodePlace, Knowledge, Library, Moment, Progress,
    RememberedTitle, SameTitles, Series, TitleHere, TitleKey, VideoHere, VideoKey, Watch,
    join_same_titles, join_title,
};

use super::correcting::{Corrected, correct};
use super::{JoinedChanges, TitleNumber, TitleToSend, WatchChange};
use crate::playing::Titles;

/// What was watched here, by the numbers that the titles have in the catalog.
///
/// A title without a sure match is not in it, so nothing is said about it to anyone.
pub(super) struct Here {
    library: Library,
    same: SameTitles,
    progress: Progress,
    titles: BTreeMap<TitleNumber, Title>,
}

struct Title {
    about: CatalogTitle,
    /// Files with different names can be the same title. A name without a file counts too.
    names: BTreeSet<TitleKey>,
    videos: TitleHere,
}

/// What is known about the account from before.
pub(super) struct Before {
    pub(super) remembered: HashMap<TitleNumber, RememberedTitle>,
    /// The titles that something here is not, with the name that it has here.
    pub(super) corrected: HashMap<TitleNumber, String>,
    /// Whether the account can remove a title.
    pub(super) can_remove: bool,
}

/// What came out of joining, for this computer and for the account.
pub(super) struct Joined {
    pub(super) changes: JoinedChanges,
    pub(super) to_send: Vec<TitleToSend>,
}

impl Here {
    pub(super) fn new(library: Library, knowledge: &Knowledge, progress: Progress) -> Self {
        let (_, same) = join_same_titles(library.clone(), knowledge, &progress);
        let watched = progress.videos.keys().map(|video| &video.title);
        let names: HashSet<_> = knowledge.titles.keys().chain(watched).collect();

        let mut titles: BTreeMap<TitleNumber, Title> = BTreeMap::new();
        let mut numbers = HashMap::new();
        for name in names {
            let shown = knowledge.matched(same.shown_as(name));
            let Some(about) = shown.or_else(|| knowledge.matched(name)) else {
                continue;
            };
            let number = (name.kind, about.id);
            let title = titles.entry(number).or_insert_with(|| Title {
                about: about.clone(),
                names: BTreeSet::new(),
                videos: TitleHere::new(),
            });
            title.names.insert(name.clone());
            numbers.insert(name.clone(), number);
        }

        for movie in &library.movies {
            if let Some(title) = title_of(&mut titles, &numbers, &movie.into()) {
                title.add_file(None, 0);
            }
        }
        for series in &library.series {
            if let Some(title) = title_of(&mut titles, &numbers, &series.into()) {
                for (place, last) in files_of(series) {
                    title.add_file(Some(place), last);
                }
            }
        }
        for (video, watch) in &progress.videos {
            if let Some(title) = title_of(&mut titles, &numbers, &video.title) {
                title.add_watch(video.episode, watch);
            }
        }

        Self {
            library,
            same,
            progress,
            titles,
        }
    }

    /// Joins these titles with what the account said about them. A title that `said` does
    /// not have is not in the account.
    pub(super) fn join(
        &self,
        numbers: &dyn Fn(TitleNumber) -> bool,
        said: &HashMap<TitleNumber, AccountTitle>,
        before: &Before,
        moment: Moment,
    ) -> Joined {
        let shown = Titles::of(&self.library, &self.same);
        let nothing = TitleHere::new();
        let mut joined = Joined {
            changes: JoinedChanges::default(),
            to_send: Vec::new(),
        };

        // Maybe nothing here is a title any more that was corrected.
        let all: BTreeSet<_> = self.titles.keys().chain(before.corrected.keys()).collect();
        for number in all.into_iter().filter(|number| numbers(**number)) {
            let title = self.titles.get(number);
            let videos = title.map_or(&nothing, |title| &title.videos);
            let remembered = before.remembered.get(number);
            let said = said.get(number);
            let wrong_name = before.corrected.get(number);

            let (new, remove) = if wrong_name.is_some() {
                let Corrected {
                    joined: new,
                    remove,
                    is_done,
                } = correct(*number, videos, remembered, said, before.can_remove, moment);
                joined.changes.corrected.extend(is_done.then_some(*number));
                (new, remove)
            } else {
                (join_title(videos, remembered, said, moment), false)
            };

            for (episode, watch) in new.here {
                let names = title.map(|title| self.names(&shown, title, episode));
                let watches = names.into_iter().flatten().map(|video| WatchChange {
                    before: self.progress.about(&video),
                    after: watch.clone(),
                    video,
                });
                joined.changes.watches.extend(watches);
            }
            let remember = new.remember.map(|remember| (*number, remember));
            joined.changes.remembered.extend(remember);
            if !new.send.is_empty() {
                let about = title.map(|title| &title.about);
                let name = about.map(|about| &about.title).or(wrong_name);
                joined.to_send.push(TitleToSend {
                    number: *number,
                    title: name.cloned().unwrap_or_default(),
                    poster: about.and_then(|about| about.poster.clone()),
                    years: about.and_then(years_of),
                    videos: new.send,
                    remove,
                });
            }
        }
        joined
    }

    /// When something was watched or marked here last.
    pub(super) fn newest(&self) -> i64 {
        let times = self.progress.videos.values().map(|watch| watch.changed_at);
        times.max().unwrap_or(0)
    }

    /// The names that a change of a video goes to, as when the viewer marks it by hand.
    fn names(
        &self,
        shown: &Titles,
        title: &Title,
        episode: Option<EpisodePlace>,
    ) -> BTreeSet<VideoKey> {
        let video_of = |title: &TitleKey| VideoKey {
            title: title.clone(),
            episode,
        };
        let mut shown_as = title.names.iter().map(|name| self.same.shown_as(name));
        let first = shown_as.clone().next();
        let video = shown_as.find(|name| shown.has(name)).or(first);
        let video = video.map(video_of);
        let known = title.names.iter().map(video_of);
        let known = known.filter(|video| self.progress.videos.contains_key(video));

        video.map_or_else(BTreeSet::new, |video| shown.names(&video, known))
    }
}

impl Title {
    fn add_file(&mut self, episode: Option<EpisodePlace>, last: u16) {
        let video = self.videos.entry(episode).or_insert_with(|| VideoHere {
            watch: Watch::default(),
            last,
        });
        // Two files can begin with the same episode. When one of them is watched, only what
        // both hold is sure to be.
        video.last = video.last.min(last);
    }

    fn add_watch(&mut self, episode: Option<EpisodePlace>, watch: &Watch) {
        let video = self.videos.entry(episode).or_insert_with(|| VideoHere {
            watch: Watch::default(),
            // Its file is gone, and nobody knows whether that held more than one.
            last: episode.map_or(0, |place| place.episode),
        });
        video.watch = std::mem::take(&mut video.watch).and(watch.clone());
    }
}

fn title_of<'a>(
    titles: &'a mut BTreeMap<TitleNumber, Title>,
    numbers: &HashMap<TitleKey, TitleNumber>,
    name: &TitleKey,
) -> Option<&'a mut Title> {
    titles.get_mut(numbers.get(name)?)
}

/// The first and the last episode of each file.
fn files_of(series: &Series) -> impl Iterator<Item = (EpisodePlace, u16)> {
    series.seasons.iter().flat_map(|season| {
        season.episodes.iter().map(|episode| {
            let place = EpisodePlace {
                season: season.number,
                episode: episode.first,
            };
            (place, episode.last)
        })
    })
}

fn years_of(about: &CatalogTitle) -> Option<String> {
    let first = about.year?;
    Some(match about.last_year.filter(|last| *last != first) {
        Some(last) => format!("{first} - {last}"),
        None => first.to_string(),
    })
}
