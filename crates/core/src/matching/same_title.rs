use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Tells whether two spellings are the same title, as in `Dune Part 2` and
/// `Dune: Part Two`.
pub(crate) fn is_same_title(a: &str, b: &str) -> bool {
    // Joined, so `H.A.R.P` and `HARP` are the same too.
    let a = words(a).concat();

    !a.is_empty() && a == words(b).concat()
}

/// Tells whether the whole name is somewhere in the text, as in `Lantern` and
/// `Lantern films`, but not in `Lanterns`.
pub(crate) fn mentions(text: &str, name: &str) -> bool {
    let (text, name) = (words(text), words(name));

    !name.is_empty() && text.windows(name.len()).any(|part| part == name)
}

/// The words of a title without signs, accents and other ways to write a number.
fn words(title: &str) -> Vec<String> {
    title
        .nfd()
        .filter(|c| !is_combining_mark(*c) && !matches!(c, '\'' | '’' | '‘' | '`'))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .filter(|word| *word != "and")
        .map(|word| one_way_to_write(word).to_owned())
        .collect()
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
            ("Night Tram '97", "Night Tram 97"),
            ("مسلسل البحر", "مسلسل البحر"),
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
            ("", ""),
            ("!!!", "???"),
        ] {
            assert!(!is_same_title(a, b), "{a:?} and {b:?}");
        }
    }

    #[test]
    fn a_name_is_found_in_a_text_as_whole_words() {
        assert!(mentions("Lantern films", "Lantern"));
        assert!(mentions("20 Years of The Long Ferry", "The Long Ferry"));
        assert!(!mentions("Lanterns", "Lantern"));
        assert!(!mentions("Lantern", "Lantern films"));
        assert!(!mentions("Lantern", "!"));
    }
}
