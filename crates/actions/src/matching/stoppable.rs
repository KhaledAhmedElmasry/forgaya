use forgaya_core::{Collection, GuideEpisode, TitleKind};

use super::{CatalogError, PictureKind, SearchHit, SeriesDetails, TitleCatalog, TitleDetails};

/// A catalog that answers nothing more once `go_on` says no. One title can need
/// many answers, and nobody should have to wait for all of them.
pub(super) struct Stoppable<'a> {
    pub(super) catalog: &'a dyn TitleCatalog,
    pub(super) go_on: &'a (dyn Fn() -> bool + Sync),
}

impl Stoppable<'_> {
    fn catalog(&self) -> Result<&dyn TitleCatalog, CatalogError> {
        if (self.go_on)() {
            Ok(self.catalog)
        } else {
            Err(CatalogError::Stopped)
        }
    }
}

impl TitleCatalog for Stoppable<'_> {
    fn search(
        &self,
        kind: TitleKind,
        title: &str,
        year: Option<u16>,
    ) -> Result<Vec<SearchHit>, CatalogError> {
        self.catalog()?.search(kind, title, year)
    }

    fn title(&self, kind: TitleKind, id: u32) -> Result<TitleDetails, CatalogError> {
        self.catalog()?.title(kind, id)
    }

    fn collection(&self, id: u32) -> Result<Collection, CatalogError> {
        self.catalog()?.collection(id)
    }

    fn series(&self, id: u32, seasons: &[u16]) -> Result<SeriesDetails, CatalogError> {
        self.catalog()?.series(id, seasons)
    }

    fn guide(&self, id: u32) -> Result<Vec<GuideEpisode>, CatalogError> {
        self.catalog()?.guide(id)
    }

    fn picture(&self, kind: PictureKind, name: &str) -> Result<Vec<u8>, CatalogError> {
        self.catalog()?.picture(kind, name)
    }
}
