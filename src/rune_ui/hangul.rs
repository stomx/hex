//! Keeps Korean words whole where a description wraps.
//!
//! A line may break between any two Hangul syllables, as between ideographs,
//! so a wrapped sentence in a narrow column ends a word in the middle
//! (`들립니` / `다.`). Korean separates its words with spaces, and CSS's
//! `word-break: keep-all` breaks only there; the Rune revision Hex pins has
//! no such setting. [`El::no_wrap_ranges`] covers the words of one text
//! instead, so the descriptions that wrap in narrow columns name theirs
//! through [`words`]. Text without Hangul names none and wraps as before.

use std::ops::Range;

/// The byte ranges of the whitespace-separated words of `copy` that contain
/// Hangul, for [`rune::El::no_wrap_ranges`].
pub(super) fn words(copy: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = None;
    for (index, character) in copy.char_indices().chain([(copy.len(), ' ')]) {
        if !separates(character) {
            start.get_or_insert(index);
        } else if let Some(from) = start.take()
            && copy[from..index].chars().any(is_hangul)
        {
            ranges.push(from..index);
        }
    }
    ranges
}

/// Whitespace that allows a break: not the no-break spaces.
fn separates(character: char) -> bool {
    character.is_whitespace() && !matches!(character, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

fn is_hangul(character: char) -> bool {
    matches!(
        character,
        '\u{1100}'..='\u{11ff}'
            | '\u{3130}'..='\u{318f}'
            | '\u{a960}'..='\u{a97f}'
            | '\u{ac00}'..='\u{d7a3}'
            | '\u{d7b0}'..='\u{d7ff}'
    )
}

#[cfg(test)]
mod tests {
    use super::words;

    #[test]
    fn each_word_with_hangul_is_one_range() {
        let copy = "Hex가 소리를 들을 수 있도록";
        let kept: Vec<&str> = words(copy).into_iter().map(|range| &copy[range]).collect();
        assert_eq!(kept, ["Hex가", "소리를", "들을", "수", "있도록"]);
    }

    #[test]
    fn words_without_hangul_and_other_languages_are_left_to_wrap() {
        assert!(words("Hold a key and talk. Hex types it.").is_empty());
        assert!(words("按住快捷键，然后开口说。 押しながら話す").is_empty());
        let copy = "Open Hex를  설치하세요,\nthen 계속";
        let kept: Vec<&str> = words(copy).into_iter().map(|range| &copy[range]).collect();
        assert_eq!(kept, ["Hex를", "설치하세요,", "계속"]);
    }

    #[test]
    fn a_no_break_space_stays_inside_its_word() {
        let copy = "5\u{a0}초 후에 시작";
        let kept: Vec<&str> = words(copy).into_iter().map(|range| &copy[range]).collect();
        assert_eq!(kept, ["5\u{a0}초", "후에", "시작"]);
    }
}
