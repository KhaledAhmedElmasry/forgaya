//! Finds the real names, pictures, sets and episodes of the viewer's titles.

mod add_details;
mod add_universes;
mod find_title;
mod match_library;
mod pictures;
mod ports;
mod search_titles;
mod stoppable;
mod work;

pub use match_library::{KEEP_FOR, MatchError, MatchProgress, Matching, keep_name};
pub use ports::{
    CatalogError, Dated, KeyVault, MatchStore, PictureKind, PosterError, PosterFolder,
    SavedCatalog, SavedMatch, SavedUniverse, SearchHit, SeriesDetails, TitleCatalog, TitleDetails,
    VaultError,
};
pub use search_titles::search_titles;
