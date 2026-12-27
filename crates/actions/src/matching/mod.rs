//! Finds the real names, posters and sets of the viewer's titles.

mod find_title;
mod match_library;
mod ports;

pub use match_library::{KEEP_FOR, MatchError, MatchProgress, Matching};
pub use ports::{
    CatalogError, Dated, KeyVault, MatchStore, PosterError, PosterFolder, SavedCatalog, SavedMatch,
    SearchHit, TitleCatalog, TitleDetails, VaultError,
};
