use forgaya_core::TitleKind;

use super::{CatalogError, SearchHit, TitleCatalog};

/// Finds titles for the words that the viewer typed, the best first.
///
/// The words may end with a year, which tells two titles of one name apart.
pub fn search_titles(
    catalog: &dyn TitleCatalog,
    kind: TitleKind,
    text: &str,
) -> Result<Vec<SearchHit>, CatalogError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(Vec::new());
    }

    // All of it first, because a number can be a part of the name.
    let hits = catalog.search(kind, text, None)?;
    match year_at_the_end(text) {
        Some((title, year)) if hits.is_empty() => catalog.search(kind, title, Some(year)),
        _ => Ok(hits),
    }
}

/// `Birthday 2015` and `Birthday (2015)` are `Birthday` of 2015.
fn year_at_the_end(text: &str) -> Option<(&str, u16)> {
    let (title, year) = text.rsplit_once(char::is_whitespace)?;
    let year = year.trim_start_matches('(').trim_end_matches(')');
    let is_year = year.len() == 4 && year.bytes().all(|digit| digit.is_ascii_digit());

    is_year
        .then(|| year.parse().ok())
        .flatten()
        .map(|year| (title.trim_end(), year))
}
