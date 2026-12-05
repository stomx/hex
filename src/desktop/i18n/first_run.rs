//! The first run's remaining strings: the time left on `"Almost ready"` and
//! the button after a practice. Kept beside the main tables so those stay
//! under the source cap.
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
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("less than a minute left", "less than a minute left"),
    ("about {} min left", "about {} min left"),
];

#[rustfmt::skip]
pub(super) const KOREAN: &[(&str, &str)] = &[
    ("less than a minute left", "1분 미만 남음"),
    ("about {} min left", "약 {}분 남음"),
];
