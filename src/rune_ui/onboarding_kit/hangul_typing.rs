//! Korean typing for the onboarding scenes, on a two-set (두벌식) keyboard.
//!
//! A scene file writes what ends up in the field: syllables such as `안`, and
//! the stray jamo of a typo, such as `ㅔㄴ`. [`expand`] turns each syllable
//! into the keys that type it, [`key_of`] names the key of each, and
//! [`press`] and [`backspace`] play them on the draft the way an input
//! method shows them: `ㅇ`, `아`, `안`, then `안ㄴ`, `안녀`, `안녕`.
//! Text without Hangul passes through unchanged.

/// The initial consonants, in Unicode's order, as compatibility jamo.
const INITIALS: [char; 19] = [
    'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ',
    'ㅌ', 'ㅍ', 'ㅎ',
];

const VOWELS: [char; 21] = [
    'ㅏ', 'ㅐ', 'ㅑ', 'ㅒ', 'ㅓ', 'ㅔ', 'ㅕ', 'ㅖ', 'ㅗ', 'ㅘ', 'ㅙ', 'ㅚ', 'ㅛ', 'ㅜ', 'ㅝ', 'ㅞ',
    'ㅟ', 'ㅠ', 'ㅡ', 'ㅢ', 'ㅣ',
];

/// The final consonants, after the one a syllable doesn't have.
const FINALS: [char; 27] = [
    'ㄱ', 'ㄲ', 'ㄳ', 'ㄴ', 'ㄵ', 'ㄶ', 'ㄷ', 'ㄹ', 'ㄺ', 'ㄻ', 'ㄼ', 'ㄽ', 'ㄾ', 'ㄿ', 'ㅀ', 'ㅁ',
    'ㅂ', 'ㅄ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];

/// Two vowel keys that make one vowel: `ㅗ` and `ㅏ` make `ㅘ`.
const VOWEL_PAIRS: [(char, char, char); 7] = [
    ('ㅗ', 'ㅏ', 'ㅘ'),
    ('ㅗ', 'ㅐ', 'ㅙ'),
    ('ㅗ', 'ㅣ', 'ㅚ'),
    ('ㅜ', 'ㅓ', 'ㅝ'),
    ('ㅜ', 'ㅔ', 'ㅞ'),
    ('ㅜ', 'ㅣ', 'ㅟ'),
    ('ㅡ', 'ㅣ', 'ㅢ'),
];

/// Two consonant keys that make one final: `ㄱ` and `ㅅ` make `ㄳ`.
const FINAL_PAIRS: [(char, char, char); 11] = [
    ('ㄱ', 'ㅅ', 'ㄳ'),
    ('ㄴ', 'ㅈ', 'ㄵ'),
    ('ㄴ', 'ㅎ', 'ㄶ'),
    ('ㄹ', 'ㄱ', 'ㄺ'),
    ('ㄹ', 'ㅁ', 'ㄻ'),
    ('ㄹ', 'ㅂ', 'ㄼ'),
    ('ㄹ', 'ㅅ', 'ㄽ'),
    ('ㄹ', 'ㅌ', 'ㄾ'),
    ('ㄹ', 'ㅍ', 'ㄿ'),
    ('ㄹ', 'ㅎ', 'ㅀ'),
    ('ㅂ', 'ㅅ', 'ㅄ'),
];

/// A syllable block taken apart into its jamo.
struct Syllable {
    initial: char,
    vowel: char,
    last: Option<char>,
}

fn syllable(c: char) -> Option<Syllable> {
    let index = (c as u32).checked_sub(0xac00).filter(|&i| i < 11_172)?;
    let (initial, vowel, last) = (index / 588, index % 588 / 28, index % 28);
    Some(Syllable {
        initial: INITIALS[initial as usize],
        vowel: VOWELS[vowel as usize],
        last: last.checked_sub(1).map(|last| FINALS[last as usize]),
    })
}

/// The syllable block for these jamo, if they make one.
fn compose(initial: char, vowel: char, last: Option<char>) -> Option<char> {
    let initial = INITIALS.iter().position(|&c| c == initial)?;
    let vowel = VOWELS.iter().position(|&c| c == vowel)?;
    let last = match last {
        Some(last) => 1 + FINALS.iter().position(|&c| c == last)?,
        None => 0,
    };
    char::from_u32(0xac00 + ((initial * 21 + vowel) * 28 + last) as u32)
}

/// Whether `c` is a jamo on its own: `ㄱ` to `ㅣ`.
pub(crate) fn is_jamo(c: char) -> bool {
    ('\u{3131}'..='\u{3163}').contains(&c)
}

fn is_vowel(c: char) -> bool {
    VOWELS.contains(&c)
}

/// The two keys behind a vowel or a final made of two, else the one.
fn split(c: char) -> (char, Option<char>) {
    VOWEL_PAIRS
        .iter()
        .chain(&FINAL_PAIRS)
        .find(|pair| pair.2 == c)
        .map_or((c, None), |&(a, b, _)| (a, Some(b)))
}

fn join_vowels(a: char, b: char) -> Option<char> {
    VOWEL_PAIRS
        .iter()
        .find(|pair| pair.0 == a && pair.1 == b)
        .map(|pair| pair.2)
}

fn join_finals(a: char, b: char) -> Option<char> {
    FINAL_PAIRS
        .iter()
        .find(|pair| pair.0 == a && pair.1 == b)
        .map(|pair| pair.2)
}

/// The keys that type `text`: one jamo per key, so `한` is `ㅎ`, `ㅏ`, `ㄴ`.
/// Everything else is a key of its own.
pub(crate) fn expand(text: &str) -> Vec<char> {
    let mut keys = Vec::with_capacity(text.len());
    for c in text.chars() {
        let mut jamo = Vec::new();
        match syllable(c) {
            Some(Syllable {
                initial,
                vowel,
                last,
            }) => {
                jamo.push(initial);
                jamo.push(vowel);
                jamo.extend(last);
            }
            None => jamo.push(c),
        }
        for j in jamo {
            let (first, second) = split(j);
            keys.push(first);
            keys.extend(second);
        }
    }
    keys
}

/// The Latin letter a jamo is on, and whether Shift is down: `ㅎ` is `g`,
/// and `ㅃ` is `Shift`+`q`. Jamo made of two keys have none.
pub(crate) fn key_of(jamo: char) -> Option<(char, bool)> {
    Some(match jamo {
        'ㅂ' => ('q', false),
        'ㅃ' => ('q', true),
        'ㅈ' => ('w', false),
        'ㅉ' => ('w', true),
        'ㄷ' => ('e', false),
        'ㄸ' => ('e', true),
        'ㄱ' => ('r', false),
        'ㄲ' => ('r', true),
        'ㅅ' => ('t', false),
        'ㅆ' => ('t', true),
        'ㅛ' => ('y', false),
        'ㅕ' => ('u', false),
        'ㅑ' => ('i', false),
        'ㅐ' => ('o', false),
        'ㅒ' => ('o', true),
        'ㅔ' => ('p', false),
        'ㅖ' => ('p', true),
        'ㅁ' => ('a', false),
        'ㄴ' => ('s', false),
        'ㅇ' => ('d', false),
        'ㄹ' => ('f', false),
        'ㅎ' => ('g', false),
        'ㅗ' => ('h', false),
        'ㅓ' => ('j', false),
        'ㅏ' => ('k', false),
        'ㅣ' => ('l', false),
        'ㅋ' => ('z', false),
        'ㅌ' => ('x', false),
        'ㅊ' => ('c', false),
        'ㅍ' => ('v', false),
        'ㅠ' => ('b', false),
        'ㅜ' => ('n', false),
        'ㅡ' => ('m', false),
        _ => return None,
    })
}

/// The draft once the key for `jamo` goes down, as an input method shows
/// it: the syllable being composed at the end takes the jamo in when it can,
/// else the jamo starts a new one. Any other character is added as it is.
pub(crate) fn press(draft: &mut String, jamo: char) {
    let joined = draft.chars().next_back().and_then(|last| join(last, jamo));
    match joined {
        Some(joined) => {
            draft.pop();
            draft.push_str(&joined);
        }
        None => draft.push(jamo),
    }
}

/// What `last`, the character being composed, and the next `jamo` become.
fn join(last: char, jamo: char) -> Option<String> {
    if !is_jamo(jamo) {
        return None;
    }
    let vowel = is_vowel(jamo);
    if let Some(Syllable {
        initial,
        vowel: v,
        last: end,
    }) = syllable(last)
    {
        return match (vowel, end) {
            (true, None) => compose(initial, join_vowels(v, jamo)?, None).map(String::from),
            (true, Some(end)) => {
                // The final goes on to start the next syllable; of two, the
                // second does.
                let (kept, moved) = match split(end) {
                    (first, Some(second)) => (Some(first), second),
                    (only, None) => (None, only),
                };
                let kept = compose(initial, v, kept)?;
                let next = compose(moved, jamo, None)?;
                Some(format!("{kept}{next}"))
            }
            (false, None) => FINALS
                .contains(&jamo)
                .then(|| compose(initial, v, Some(jamo)))
                .flatten()
                .map(String::from),
            (false, Some(end)) => {
                compose(initial, v, Some(join_finals(end, jamo)?)).map(String::from)
            }
        };
    }
    if !is_jamo(last) {
        return None;
    }
    match (is_vowel(last), vowel) {
        (false, true) => compose(last, jamo, None).map(String::from),
        (true, true) => join_vowels(last, jamo).map(String::from),
        _ => None,
    }
}

/// `c` without the last of the two keys it is made of, if it is made of two.
fn shorter(c: char) -> Option<char> {
    split(c).1.map(|_| split(c).0)
}

/// The draft once Backspace is pressed: the syllable being composed loses
/// its last jamo (`안` to `아` to `ㅇ`), and any other character goes whole.
pub(crate) fn backspace(draft: &mut String) {
    let Some(last) = draft.pop() else {
        return;
    };
    let rest = match syllable(last) {
        Some(Syllable {
            initial,
            vowel,
            last: Some(end),
        }) => compose(initial, vowel, shorter(end)),
        Some(Syllable {
            initial,
            vowel,
            last: None,
        }) => match shorter(vowel) {
            Some(first) => compose(initial, first, None),
            None => Some(initial),
        },
        None if is_jamo(last) => shorter(last),
        None => None,
    };
    draft.extend(rest);
}

/// How many Backspace presses empty `draft`.
pub(crate) fn backspaces(draft: &str) -> usize {
    let mut draft = draft.to_string();
    let mut presses = 0;
    while !draft.is_empty() {
        backspace(&mut draft);
        presses += 1;
    }
    presses
}

/// `text` typed onto `draft`, key by key.
pub(crate) fn type_text(draft: &mut String, text: &str) {
    for key in expand(text) {
        press(draft, key);
    }
}

/// The Latin letters that type `text` with the keyboard in English mode,
/// which is what comes out when a scene's fingers are in the wrong mode.
#[cfg(test)]
pub(crate) fn english_mode(text: &str) -> String {
    expand(text)
        .into_iter()
        .map(|key| match key_of(key) {
            Some((letter, true)) => letter.to_ascii_uppercase(),
            Some((letter, false)) => letter,
            None => key,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> String {
        let mut draft = String::new();
        type_text(&mut draft, text);
        draft
    }

    /// The draft after each key of `text`.
    fn states(text: &str) -> Vec<String> {
        let mut draft = String::new();
        expand(text)
            .into_iter()
            .map(|key| {
                press(&mut draft, key);
                draft.clone()
            })
            .collect()
    }

    #[test]
    fn a_syllable_is_typed_one_jamo_at_a_time() {
        assert_eq!(expand("한글"), ['ㅎ', 'ㅏ', 'ㄴ', 'ㄱ', 'ㅡ', 'ㄹ']);
        assert_eq!(expand("왕"), ['ㅇ', 'ㅗ', 'ㅏ', 'ㅇ']);
        assert_eq!(expand("닭"), ['ㄷ', 'ㅏ', 'ㄹ', 'ㄱ']);
        assert_eq!(expand("Hi, 네"), ['H', 'i', ',', ' ', 'ㄴ', 'ㅔ']);
    }

    #[test]
    fn the_draft_builds_up_the_way_an_input_method_shows_it() {
        assert_eq!(states("안녕"), ["ㅇ", "아", "안", "안ㄴ", "안녀", "안녕"]);
        // A cluster forms at the end of `달`, then gives `ㄱ` back.
        assert_eq!(states("달가"), ["ㄷ", "다", "달", "닭", "달가"]);
        assert_eq!(states("왜"), ["ㅇ", "오", "왜"]);
        assert_eq!(states("와"), ["ㅇ", "오", "와"]);
    }

    #[test]
    fn spelled_words_come_out_as_written() {
        for word in [
            "안녕하세요",
            "닭이",
            "읽어요",
            "없어요",
            "값이",
            "앉아서",
            "의사",
            "좋아요",
            "꽃이 예뻐요",
            "있습니다",
            "됐습니다",
            "끝났으니",
            "쌌어요",
            "각가",
            "넵, 네네",
            "Jay님이 CEO로 정했다",
        ] {
            assert_eq!(typed(word), word);
        }
    }

    #[test]
    fn keys_out_of_order_stay_apart() {
        // A vowel before its consonant, and a final before its vowel.
        assert_eq!(states("ㅔㄴ"), ["ㅔ", "ㅔㄴ"]);
        assert_eq!(typed("ㅏㄴ녕"), "ㅏㄴ녕");
        assert_eq!(typed("능즐"), "능즐");
        assert_eq!(typed("소니"), "소니");
    }

    #[test]
    fn backspace_takes_one_jamo_off_the_syllable_being_composed() {
        let mut draft = String::from("그건 닭");
        let mut left = Vec::new();
        for _ in 0..10 {
            backspace(&mut draft);
            left.push(draft.clone());
        }
        assert_eq!(
            left,
            [
                "그건 달",
                "그건 다",
                "그건 ㄷ",
                "그건 ",
                "그건",
                "그거",
                "그ㄱ",
                "그",
                "ㄱ",
                ""
            ]
            .map(String::from)
        );
        let mut draft = String::from("왜");
        backspace(&mut draft);
        assert_eq!(draft, "오");
        let mut draft = String::from("ok");
        backspace(&mut draft);
        assert_eq!(draft, "o");
    }

    #[test]
    fn a_shifted_key_is_typed_for_a_double_consonant_or_vowel() {
        assert_eq!(key_of('ㅆ'), Some(('t', true)));
        assert_eq!(key_of('ㅖ'), Some(('p', true)));
        assert_eq!(key_of('ㅎ'), Some(('g', false)));
        assert_eq!(key_of('ㅘ'), None);
        assert_eq!(key_of('a'), None);
        assert_eq!(expand("례"), ['ㄹ', 'ㅖ']);
    }

    #[test]
    fn every_letter_key_types_a_jamo() {
        let letters: std::collections::BTreeSet<char> = INITIALS
            .iter()
            .chain(&VOWELS)
            .chain(&FINALS)
            .filter_map(|&jamo| key_of(jamo))
            .map(|(letter, _)| letter)
            .collect();
        assert_eq!(letters.len(), 26);
    }

    #[test]
    fn the_wrong_mode_types_latin_letters_for_the_jamo() {
        assert_eq!(english_mode("안녕하세요"), "dkssudgktpdy");
        assert_eq!(english_mode("쌌어요"), "TkTdjdy");
    }
}
