/// Tells the video that Forgaya opened from others that the viewer opens in the same
/// window of VLC.
///
/// VLC gives a new number to everything that is opened in it. That number is safer than
/// the name of the file, because `S01E01.mkv` can be in two folders.
#[derive(Debug)]
pub(crate) struct OurVideo {
    file_name: String,
    number: Option<i64>,
}

impl OurVideo {
    pub(crate) fn new(file_name: String) -> Self {
        Self {
            file_name,
            number: None,
        }
    }

    /// Whether VLC plays our video, by what it says about the one that it plays.
    pub(crate) fn is(&mut self, number: Option<i64>, file_name: Option<&str>) -> bool {
        if let (Some(ours), Some(number)) = (self.number, number) {
            return ours == number;
        }

        // VLC opens ours first. If it does not say what it plays, that is ours.
        let is_ours = file_name.is_none_or(|name| name == self.file_name);
        if is_ours {
            self.number = number;
        }
        is_ours
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boats() -> OurVideo {
        OurVideo::new("Boats.mkv".to_owned())
    }

    #[test]
    fn another_video_is_not_ours_and_coming_back_is() {
        let mut ours = boats();

        assert!(ours.is(Some(3), Some("Boats.mkv")));
        assert!(!ours.is(Some(4), Some("Tide.mkv")));
        assert!(ours.is(Some(3), Some("Boats.mkv")));
    }

    #[test]
    fn a_video_of_the_same_name_from_another_folder_is_not_ours() {
        let mut ours = boats();
        ours.is(Some(3), Some("Boats.mkv"));

        assert!(!ours.is(Some(4), Some("Boats.mkv")));
    }

    #[test]
    fn without_a_name_the_number_decides() {
        let mut ours = boats();

        assert!(ours.is(Some(3), None));
        assert!(ours.is(Some(3), None));
        assert!(!ours.is(Some(4), None));
    }

    #[test]
    fn without_a_number_the_name_decides() {
        let mut ours = boats();

        assert!(ours.is(None, Some("Boats.mkv")));
        assert!(!ours.is(None, Some("Tide.mkv")));
        assert!(ours.is(None, Some("Boats.mkv")));
    }

    // The computer can be busy when VLC opens, and the viewer quick.
    #[test]
    fn a_video_that_was_there_at_the_first_look_can_already_be_another_one() {
        let mut ours = boats();

        assert!(!ours.is(Some(4), Some("Tide.mkv")));
        assert!(ours.is(Some(3), Some("Boats.mkv")));
        assert!(!ours.is(Some(4), Some("Tide.mkv")));
    }
}
