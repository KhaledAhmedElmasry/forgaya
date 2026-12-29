//! What is sent to TrackIt, as it reads it.

use forgaya_actions::TitleToSend;
use forgaya_core::{PlaceToSend, TitleKind, VideoToSend};
use serde_json::{Map, Value, json};

/// Only what TrackIt needs to know: never the path of a file.
pub(crate) fn changes(titles: &[TitleToSend]) -> Value {
    json!({ "changes": titles.iter().map(change).collect::<Vec<_>>() })
}

fn change(title: &TitleToSend) -> Value {
    let (kind, id) = title.number;
    let mut change = json!({
        "tmdbId": id,
        "mediaType": match kind {
            TitleKind::Movie => "movie",
            TitleKind::Series => "tv",
        },
        "title": title.title,
        "posterPath": title.poster,
        // TrackIt refuses `null` here, and with it all that is sent.
        "yearRange": title.years.as_deref().unwrap_or_default(),
        "videos": title.videos.iter().map(video).collect::<Vec<_>>(),
    });
    // Only a TrackIt that said that it can do this gets it.
    if title.remove {
        change["remove"] = true.into();
    }
    change
}

/// What is left out stays as it is in the account.
fn video(video: &VideoToSend) -> Value {
    let mut fields = Map::new();
    if let Some(place) = video.episode {
        fields.insert("season".to_owned(), place.season.into());
        fields.insert("episode".to_owned(), place.episode.into());
    }
    fields.insert("at".to_owned(), video.at.into());
    if let Some(watched) = video.watched {
        fields.insert("watched".to_owned(), watched.into());
    }
    match video.place {
        PlaceToSend::Unchanged => {}
        PlaceToSend::Nowhere => {
            fields.insert("position".to_owned(), Value::Null);
        }
        PlaceToSend::At(position) => {
            let position = json!({
                "seconds": position.elapsed().as_secs(),
                "length": position.length().as_secs(),
            });
            fields.insert("position".to_owned(), position);
        }
    }
    fields.into()
}
