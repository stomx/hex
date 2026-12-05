//! The first run's remaining strings: the time left on `"Almost ready"`, the
//! practice's score card, and the button after it. Kept beside the main
//! tables so those stay under the source cap.
//!
//! Only Korean is translated here. Every other language carries the English
//! text until a speaker of that language writes and reviews theirs, as
//! `"Watch another one"` does in the onboarding table.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
/// All English for now; Traditional Chinese follows the Simplified column.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("less than a minute left", ["less than a minute left"; 6]),
    ("about {} min left", ["about {} min left"; 6]),
    ("New high score · best was {best}", ["New high score · best was {best}"; 6]),
    ("New high score", ["New high score"; 6]),
    ("Ties your best", ["Ties your best"; 6]),
    ("Your best is {best}", ["Your best is {best}"; 6]),
    ("words said", ["words said"; 6]),
    ("keys typed", ["keys typed"; 6]),
    ("start to finish", ["start to finish"; 6]),
    ("Try dictating again", ["Try dictating again"; 6]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
    ("New high score · best was {best}", "New high score · best was {best}"),
    ("New high score", "New high score"),
    ("Ties your best", "Ties your best"),
    ("Your best is {best}", "Your best is {best}"),
    ("words said", "words said"),
    ("keys typed", "keys typed"),
    ("start to finish", "start to finish"),
    ("Try dictating again", "Try dictating again"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
    ("New high score · best was {best}", "New high score · best was {best}"),
    ("New high score", "New high score"),
    ("Ties your best", "Ties your best"),
    ("Your best is {best}", "Your best is {best}"),
    ("words said", "words said"),
    ("keys typed", "keys typed"),
    ("start to finish", "start to finish"),
    ("Try dictating again", "Try dictating again"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
    ("New high score · best was {best}", "New high score · best was {best}"),
    ("New high score", "New high score"),
    ("Ties your best", "Ties your best"),
    ("Your best is {best}", "Your best is {best}"),
    ("words said", "words said"),
    ("keys typed", "keys typed"),
    ("start to finish", "start to finish"),
    ("Try dictating again", "Try dictating again"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
    ("New high score · best was {best}", "New high score · best was {best}"),
    ("New high score", "New high score"),
    ("Ties your best", "Ties your best"),
    ("Your best is {best}", "Your best is {best}"),
    ("words said", "words said"),
    ("keys typed", "keys typed"),
    ("start to finish", "start to finish"),
    ("Try dictating again", "Try dictating again"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
    ("New high score · best was {best}", "New high score · best was {best}"),
    ("New high score", "New high score"),
    ("Ties your best", "Ties your best"),
    ("Your best is {best}", "Your best is {best}"),
    ("words said", "words said"),
    ("keys typed", "keys typed"),
    ("start to finish", "start to finish"),
    ("Try dictating again", "Try dictating again"),
];

#[rustfmt::skip]
pub(super) const KOREAN: &[(&str, &str)] = &[
    ("less than a minute left", "1분 미만 남음"),
    ("about {} min left", "약 {}분 남음"),
    ("New high score · best was {best}", "최고 기록 경신 · 이전 기록 {best}"),
    ("New high score", "최고 기록 경신"),
    ("Ties your best", "최고 기록과 같음"),
    ("Your best is {best}", "내 최고 기록은 {best}"),
    ("words said", "말한 단어"),
    ("keys typed", "누른 키"),
    ("start to finish", "처음부터 끝까지"),
    ("Try dictating again", "받아쓰기 다시 해 보기"),
];
