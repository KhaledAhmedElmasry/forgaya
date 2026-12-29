use std::collections::BTreeMap;

use super::{TitleNumber, TitleToSend};

/// The website takes no more than this at once.
pub(super) const MOST_TITLES: usize = 100;
pub(super) const MOST_VIDEOS: usize = 2_000;

/// How often a title is sent in one sync, if the account keeps answering something else.
const TRIES: usize = 3;

/// The titles that still have to be sent.
#[derive(Default)]
pub(super) struct Sending {
    titles: BTreeMap<TitleNumber, TitleToSend>,
    tries: BTreeMap<TitleNumber, usize>,
}

impl Sending {
    pub(super) fn of(titles: Vec<TitleToSend>) -> Self {
        let mut sending = Self::default();
        for title in titles {
            let parts = title.videos.len().div_ceil(MOST_VIDEOS);
            sending.tries.insert(title.number, TRIES + parts);
            sending.titles.insert(title.number, title);
        }
        sending
    }

    /// As much as goes at once. A long series is cut in parts, and what is left of it
    /// comes back with [`Self::again`].
    pub(super) fn next(&mut self) -> Vec<TitleToSend> {
        let mut batch = Vec::new();
        let mut room = MOST_VIDEOS;
        while batch.len() < MOST_TITLES
            && room > 0
            && let Some((number, mut title)) = self.titles.pop_first()
        {
            title.videos.truncate(room);
            room -= title.videos.len();
            if let Some(tries) = self.tries.get_mut(&number) {
                *tries -= 1;
            }
            batch.push(title);
        }
        batch
    }

    /// What is still different after the account answered.
    pub(super) fn again(&mut self, titles: Vec<TitleToSend>) {
        for title in titles {
            if self
                .tries
                .get(&title.number)
                .is_some_and(|tries| *tries > 0)
            {
                self.titles.insert(title.number, title);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use forgaya_core::{EpisodePlace, PlaceToSend, TitleKind, VideoToSend};

    use super::*;

    fn title(id: u32, episodes: u16) -> TitleToSend {
        TitleToSend {
            number: (TitleKind::Series, id),
            title: "Tide".to_owned(),
            poster: None,
            years: None,
            videos: (1..=episodes)
                .map(|episode| VideoToSend {
                    episode: Some(EpisodePlace { season: 1, episode }),
                    at: 1,
                    watched: Some(true),
                    place: PlaceToSend::Unchanged,
                })
                .collect(),
            remove: false,
        }
    }

    fn sizes(sending: &mut Sending) -> Vec<(usize, usize)> {
        std::iter::from_fn(|| {
            let batch = sending.next();
            let videos = batch.iter().map(|title| title.videos.len()).sum();
            (!batch.is_empty()).then_some((batch.len(), videos))
        })
        .collect()
    }

    #[test]
    fn many_titles_go_a_hundred_at_a_time() {
        let mut sending = Sending::of((0..250).map(|id| title(id, 2)).collect());

        assert_eq!(sizes(&mut sending), [(100, 200), (100, 200), (50, 100)]);
    }

    #[test]
    fn no_more_than_two_thousand_videos_go_at_once() {
        let mut sending = Sending::of(vec![title(1, 1_500), title(2, 1_500), title(3, 10)]);

        assert_eq!(sizes(&mut sending), [(2, 2_000), (1, 10)]);
    }

    #[test]
    fn a_title_that_never_becomes_the_same_is_given_up_until_the_next_sync() {
        let mut sending = Sending::of(vec![title(1, 1)]);
        let mut times = 0;
        while !sending.next().is_empty() {
            times += 1;
            sending.again(vec![title(1, 1)]);
        }

        assert_eq!(times, 4);
    }
}
