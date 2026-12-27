//! Finds the real names, posters and sets of the viewer's titles.

mod find_title;
mod match_library;
mod ports;
mod search_titles;
mod stoppable;

pub use match_library::{KEEP_FOR, MatchError, MatchProgress, Matching, keep_name};
pub use ports::{
    CatalogError, Dated, KeyVault, MatchStore, PosterError, PosterFolder, SavedCatalog, SavedMatch,
    SearchHit, TitleCatalog, TitleDetails, VaultError,
};
pub use search_titles::search_titles;
