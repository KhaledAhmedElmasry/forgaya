use std::path::Path;

/// The path of a file as the kind of address that VLC takes.
pub(crate) fn file_address(file: &Path) -> String {
    address(&file.to_string_lossy(), cfg!(windows))
}

fn address(path: &str, is_windows: bool) -> String {
    let path = if is_windows {
        path.replace('\\', "/")
    } else {
        path.to_owned()
    };
    let start = if path.starts_with("//") {
        // A folder on another computer: `//server/films`.
        "file:"
    } else if path.starts_with('/') {
        "file://"
    } else {
        "file:///"
    };

    let letters = path.bytes().enumerate().map(|(index, byte)| {
        let is_drive = is_windows && index == 1 && byte == b':';
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) || is_drive {
            char::from(byte).to_string()
        } else {
            format!("%{byte:02X}")
        }
    });
    std::iter::once(start.to_owned()).chain(letters).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_with_a_meaning_in_an_address_are_written_as_numbers() {
        assert_eq!(
            address("/films/50% a#b?c;d,e&f.srt", false),
            "file:///films/50%25%20a%23b%3Fc%3Bd%2Ce%26f.srt"
        );
        assert_eq!(address("/صوت.srt", false), "file:///%D8%B5%D9%88%D8%AA.srt");
    }

    #[test]
    fn paths_of_windows_are_understood() {
        assert_eq!(
            address(r"E:\Media\Boats\en: a.srt", true),
            "file:///E:/Media/Boats/en%3A%20a.srt"
        );
        assert_eq!(
            address(r"\\server\films\a.srt", true),
            "file://server/films/a.srt"
        );
    }
}
