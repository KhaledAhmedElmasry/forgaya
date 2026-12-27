use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

/// Builds a pattern that is written in this crate, so it is always valid.
pub(super) fn pattern(source: &str) -> Regex {
    Regex::new(source).expect("the patterns of this crate are valid")
}

/// The name of a file without its folder and extension.
pub(crate) fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);

    match name.rfind('.') {
        Some(dot) if dot > 0 => &name[..dot],
        _ => name,
    }
}

/// Two names with the same key are the same title.
pub(crate) fn key(name: &str) -> String {
    name.replace('&', " and ")
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Turns the digits of Arabic keyboards into the ones the rules look for.
pub(super) fn plain_digits(name: &str) -> Cow<'_, str> {
    if !name.contains(|c| matches!(c, '٠'..='٩')) {
        return Cow::Borrowed(name);
    }

    name.chars()
        .map(|c| match c {
            '٠'..='٩' => char::from_digit(u32::from(c) - u32::from('٠'), 10).unwrap_or(c),
            _ => c,
        })
        .collect::<String>()
        .into()
}

/// Makes a name readable: the marks of download sites go, and the dots or
/// underscores that stand for spaces become spaces.
pub(super) fn readable(name: &str) -> String {
    static INNER_EXTENSION: LazyLock<Regex> = LazyLock::new(|| {
        pattern(r"(?i)^(.+?)\.(?:mkv|mp4|avi|m4v|mov|wmv|webm)(?:[^\p{L}\d].*)?$")
    });
    static SITE: LazyLock<Regex> = LazyLock::new(|| {
        pattern(r"(?i)^\s*(?:(?:\[[^\]]*\]\s*)+|www\.\S+\s+-\s+|[\p{L}\d]+ _ )(\S.*)$")
    });

    let name = plain_digits(name);
    let name = INNER_EXTENSION.replace(&name, "$1");
    let name = SITE.replace(&name, "$1");

    if name.trim().contains(' ') {
        return name
            .split_whitespace()
            .map(spaced_if_dotted)
            .collect::<Vec<_>>()
            .join(" ");
    }

    spaced(&name)
}

/// One word can be a whole release name, as in `Site _ The.Long.Ferry.1994`.
fn spaced_if_dotted(word: &str) -> Cow<'_, str> {
    if word.matches('.').count() >= 2 && word.split('.').any(|part| part.len() > 1) {
        spaced(word).into()
    } else {
        Cow::Borrowed(word)
    }
}

fn spaced(name: &str) -> String {
    static LETTERS_AND_DOTS: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"(?:^|[._])((?:\p{Lu}\.){2,}\p{Lu}?)(?:\.|_|-|$)"));

    let has_dots = name.contains(['.', '_']);
    let is_words = name
        .split('-')
        .any(|part| part.chars().filter(|c| c.is_alphabetic()).count() > 1);
    if !has_dots && is_words && name.matches('-').count() >= 2 {
        return name.replace('-', " ");
    }

    // Initials such as `H.A.R.P.` keep their dots.
    if let Some(initials) = LETTERS_AND_DOTS.captures(name).and_then(|c| c.get(1)) {
        let (before, after) = (&name[..initials.start()], &name[initials.end()..]);
        let mut initials = initials.as_str().to_owned();
        if after.starts_with('.') || !initials.ends_with('.') && !after.is_empty() {
            initials.push('.');
        }
        return format!(
            "{}{initials} {}",
            dots_to_spaces(before),
            dots_to_spaces(after)
        )
        .trim()
        .to_owned();
    }

    dots_to_spaces(name)
}

fn dots_to_spaces(name: &str) -> String {
    name.split(['.', '_'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Takes away what is left at the ends of a title after it is cut.
pub(super) fn trim_title(title: &str) -> &str {
    let title = title.trim_matches(|c: char| {
        c.is_whitespace() || matches!(c, '-' | '_' | '[' | ']' | '(' | '{' | '}' | ',' | '~' | '+')
    });

    // A closing bracket belongs to the title only with its opening one.
    if title.ends_with(')') && !title.contains('(') {
        trim_title(&title[..title.len() - 1])
    } else {
        title
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stem_is_the_name_alone() {
        assert_eq!(stem("Season 1/S01E02.The Tagger.mkv"), "S01E02.The Tagger");
        assert_eq!(stem("film.mkv.mkv"), "film.mkv");
        assert_eq!(stem("folder.one/film"), "film");
    }

    #[test]
    fn spelling_differences_give_the_same_key() {
        assert_eq!(key("Harbour Nine-Nine"), key("harbour nine nine"));
        assert_eq!(key("H.A.R.P"), key("H.A.R.P."));
        assert_eq!(key("Salt & Sand"), key("Salt and Sand"));
        assert_eq!(key("Captain’s Tide"), key("Captains Tide"));
        assert_ne!(key("Second Sun 1"), key("Second Sun 2"));
        assert_ne!(key("البحر"), key("النهر"));
    }
}
