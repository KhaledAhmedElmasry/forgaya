use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Tells whether two spellings are the same title, as in `Dune Part 2` and
/// `Dune: Part Two`.
pub(crate) fn is_same_title(a: &str, b: &str) -> bool {
    // Joined, so `H.A.R.P` and `HARP` are the same too.
    let a = words(a).concat();

    !a.is_empty() && a == words(b).concat()
}

/// The words of a title, read once to be compared with many others.
#[derive(Debug, Clone)]
pub(crate) struct TitleWords(Vec<String>);

impl TitleWords {
    pub(crate) fn of(title: &str) -> Self {
        Self(words(title))
    }

    /// Tells whether the whole name is somewhere in this title, as in `Lantern`
    /// and `Lantern films`, but not in `Lanterns`.
    pub(crate) fn mention(&self, name: &Self) -> bool {
        let name = &name.0;

        !name.is_empty() && self.0.windows(name.len()).any(|part| part == name)
    }
}

/// The words of a title without signs, accents and other ways to write a number.
fn words(title: &str) -> Vec<String> {
    title
        .nfd()
        .filter(|c| !is_accent(*c) && !matches!(c, '\'' | '’' | '‘' | '`'))
        .map(|c| match c {
            c if c.is_alphanumeric() || is_combining_mark(c) => c,
            _ => ' ',
        })
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .filter(|word| *word != "and")
        .map(|word| one_way_to_write(word).to_owned())
        .collect()
}

/// The marks that people leave out: those of Latin, Greek and Cyrillic letters,
/// the vowels of Hebrew and Arabic, and the choice between two looks of a sign. In
/// Hindi and Japanese a mark makes another letter, so those stay.
fn is_accent(c: char) -> bool {
    matches!(
        c,
        '\u{300}'..='\u{36f}' | '\u{5b0}'..='\u{5c7}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{fe00}'..='\u{fe0f}'
    )
}

fn one_way_to_write(word: &str) -> &str {
    match word {
        "one" => "1",
        "two" | "ii" => "2",
        "three" | "iii" => "3",
        "four" | "iv" => "4",
        "five" | "v" => "5",
        "six" | "vi" => "6",
        "seven" | "vii" => "7",
        "eight" | "viii" => "8",
        "nine" | "ix" => "9",
        "ten" | "x" => "10",
        "vol" => "volume",
        "pt" => "part",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spellings_of_one_title_are_the_same() {
        for (a, b) in [
            ("The Long Ferry", "the long ferry"),
            ("Paper Boats Vol 2", "Paper Boats: Vol. 2"),
            ("Paper Boats Vol.2", "Paper Boats: Vol. 2"),
            ("Paper Boats Volume 2", "Paper Boats: Vol. 2"),
            ("Dune Harbor Part 2", "Dune Harbor: Part Two"),
            ("Lantern II", "Lantern 2"),
            ("Kings Songbirds Snakes", "Kings: Songbirds & Snakes"),
            ("Salt and Sand", "Salt & Sand"),
            ("The Bakers Daughter", "The Baker’s Daughter"),
            ("Amelie and the Sea", "Amélie and the Sea"),
            ("H.A.R.P", "H.A.R.P."),
            ("I ❤\u{fe0f} Ferries", "I ❤ Ferries"),
            ("Night Tram '97", "Night Tram 97"),
            ("مسلسل البحر", "مسلسل البحر"),
            ("أمواج البَحر", "امواج البحر"),
        ] {
            assert!(is_same_title(a, b), "{a:?} and {b:?}");
        }
    }

    #[test]
    fn other_titles_are_not() {
        for (a, b) in [
            ("Lantern", "Lantern II"),
            ("Lantern II", "Lantern III"),
            ("The Long Ferry", "The Long Ferry Returns"),
            ("Ferry", "The Long Ferry"),
            // These marks are letters, not accents.
            ("कल", "काला"),
            ("がき", "かき"),
            ("", ""),
            ("!!!", "???"),
        ] {
            assert!(!is_same_title(a, b), "{a:?} and {b:?}");
        }
    }

    #[test]
    fn a_name_is_found_in_a_text_as_whole_words() {
        let mentions = |text: &str, name: &str| TitleWords::of(text).mention(&TitleWords::of(name));

        assert!(mentions("Lantern films", "Lantern"));
        assert!(mentions("20 Years of The Long Ferry", "The Long Ferry"));
        assert!(!mentions("Lanterns", "Lantern"));
        assert!(!mentions("Lantern", "Lantern films"));
        assert!(!mentions("Lantern", "!"));
    }
}
