use std::fmt;

/// The key of the viewer. TMDB gives everyone two that open the same doors: a
/// short “API key” and a long “API Read Access Token”. Both work here.
#[derive(Clone, PartialEq, Eq)]
pub struct TmdbKey(String);

impl TmdbKey {
    /// Takes what the viewer typed or pasted. It is `None` if that is empty.
    #[must_use]
    pub fn new(typed: &str) -> Option<Self> {
        let key: String = typed.split_whitespace().collect();
        (!key.is_empty()).then_some(Self(key))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The long one is a signed token, and those always start like this.
    pub(crate) fn is_token(&self) -> bool {
        self.0.starts_with("eyJ")
    }
}

/// The key itself must never end up in a log.
impl fmt::Debug for TmdbKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TmdbKey(hidden)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_key_loses_its_spaces_and_line_breaks() {
        assert_eq!(TmdbKey::new("  abc\n123 ").unwrap().as_str(), "abc123");
        assert_eq!(TmdbKey::new(" \n "), None);
    }

    #[test]
    fn the_key_is_never_printed() {
        let key = TmdbKey::new("abc123").unwrap();

        assert!(!format!("{key:?}").contains("abc123"));
    }
}
