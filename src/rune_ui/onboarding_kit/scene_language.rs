//! The onboarding scenes in the interface language.
//!
//! A scene is one language's jokes and typos, so a language gets a whole
//! file of its own, `scenes/<code>/<name>.scene` beside the English one,
//! rather than a row in every language's table. Every language without a
//! file plays the English scene. The words around a scene that no file
//! writes (the receipt, the group's notices, the score's units) are
//! [`Words`].

use crate::desktop::i18n;

/// The scenes written in Korean, under the names of their English
/// counterparts (`scene_script::SCENES` and the sketches).
const KOREAN: &[(&str, &str)] = &[
    ("default.scene", include_str!("scenes/ko/default.scene")),
    ("C-v3.scene", include_str!("scenes/ko/C-v3.scene")),
    ("C-plus.scene", include_str!("scenes/ko/C-plus.scene")),
    (
        "sketch-first-date.scene",
        include_str!("scenes/ko/sketch-first-date.scene"),
    ),
    (
        "sketch-dream-job.scene",
        include_str!("scenes/ko/sketch-dream-job.scene"),
    ),
    (
        "sketch-family-group.scene",
        include_str!("scenes/ko/sketch-family-group.scene"),
    ),
];

/// How many languages a scene is cached in: English, and Korean.
pub(crate) const LANGUAGES: usize = 2;

/// Which of [`LANGUAGES`] the interface is in, for a cache of parsed
/// scenes.
pub(crate) fn language() -> usize {
    usize::from(i18n::is_korean())
}

/// The scene `name` in the interface language: its own file if the language
/// has one, else the English `source`.
pub(crate) fn source(name: &str, english: &'static str) -> &'static str {
    if i18n::is_korean()
        && let Some((_, korean)) = KOREAN.iter().find(|(file, _)| *file == name)
    {
        return korean;
    }
    english
}

/// The words around a scene, with `{boss}`, `{title}`, `{who}`, `{name}` and
/// `{n}` filled in by whoever uses them.
pub(crate) struct Words {
    /// The line under `"Without Hex"` when a scene writes none.
    pub(crate) lead: &'static str,
    /// Messages, as the fake apps and notifications around a scene show it:
    /// the app's name, when a message came, and where, as `{from}` and
    /// `{place}`.
    pub(crate) messages_app: &'static str,
    pub(crate) now: &'static str,
    pub(crate) example: &'static str,
    pub(crate) from_place: &'static str,
    /// Under your newest message once it has been read.
    pub(crate) read: &'static str,
    /// The title that slams in as autocorrect swaps a word.
    pub(crate) slam: &'static str,
    /// The notice when you are cut off: `{boss}` and `{title}`.
    pub(crate) removed: &'static str,
    pub(crate) left: &'static str,
    pub(crate) blocked: &'static str,
    pub(crate) undelivered: &'static str,
    /// Why the field is gone once you are.
    pub(crate) removed_field: &'static str,
    pub(crate) left_field: &'static str,
    pub(crate) blocked_field: &'static str,
    pub(crate) undelivered_field: &'static str,
    /// The notice when someone renames the thread: `{who}` and `{name}`.
    pub(crate) renamed: &'static str,
    /// A length of time in the score, `{n}` of them.
    pub(crate) seconds: &'static str,
    /// How many typos the score counts.
    pub(crate) no_typos: &'static str,
    pub(crate) one_typo: &'static str,
    pub(crate) typos: &'static str,
}

const ENGLISH: Words = Words {
    lead: "One quick reply by hand.",
    messages_app: "Messages",
    now: "now",
    example: "example",
    from_place: "{from} in {place}",
    read: "Read",
    slam: "AUTOCORRECT",
    removed: "{boss} removed you from \u{201c}{title}\u{201d}",
    left: "{boss} left the conversation",
    blocked: "{boss} blocked you",
    undelivered: "Message not delivered",
    removed_field: "You are no longer in this conversation.",
    left_field: "There's no one left to read this.",
    blocked_field: "You can't message {boss}.",
    undelivered_field: "Your messages aren't getting through.",
    renamed: "{who} named the conversation \u{201c}{name}\u{201d}",
    seconds: "{n} seconds",
    no_typos: "no typos",
    one_typo: "1 typo",
    typos: "{n} typos",
};

const KOREAN_WORDS: Words = Words {
    lead: "직접 빠르게 한 번 답해 보세요.",
    messages_app: "메시지",
    now: "지금",
    example: "예시",
    from_place: "{from} · {place}",
    read: "읽음",
    slam: "자동 수정",
    removed: "{boss}님이 나를 \u{201c}{title}\u{201d} 대화에서 내보냈습니다",
    left: "{boss}님이 대화에서 나갔습니다",
    blocked: "{boss}님이 나를 차단했습니다",
    undelivered: "메시지가 전달되지 않았습니다",
    removed_field: "더 이상 이 대화에 참여하고 있지 않습니다.",
    left_field: "이 메시지를 읽을 사람이 아무도 없습니다.",
    blocked_field: "{boss}님에게 메시지를 보낼 수 없습니다.",
    undelivered_field: "메시지가 전달되지 않고 있습니다.",
    renamed: "{who}님이 대화 이름을 \u{201c}{name}\u{201d}(으)로 변경했습니다",
    seconds: "{n}초",
    no_typos: "오타 없음",
    one_typo: "오타 1개",
    typos: "오타 {n}개",
};

pub(crate) fn words() -> &'static Words {
    if i18n::is_korean() {
        &KOREAN_WORDS
    } else {
        &ENGLISH
    }
}

/// `template` with each `{name}` replaced by its value.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(template.to_string(), |text, (name, value)| {
            text.replace(&format!("{{{name}}}"), value)
        })
}

#[cfg(test)]
mod tests {
    use super::super::hangul_typing::english_mode;
    use super::super::scene_script::{self, Cheer, Op, SCENES, Script};
    use super::super::sketches::SKETCHES;
    use super::super::typing::{self, Scene, Timing, Who};
    use super::*;

    /// Plays the rest of the test with the interface in Korean.
    fn in_korean() {
        i18n::apply(Some("ko"));
    }

    /// The English scene a Korean one is named for.
    fn english(name: &str) -> &'static str {
        SCENES
            .iter()
            .chain(&SKETCHES)
            .find(|(english, _)| *english == name)
            .map(|(_, src)| *src)
            .expect("an English scene")
    }

    fn parse(name: &str, src: &'static str) -> Script<'static> {
        let parse = if name.starts_with("sketch-") {
            scene_script::parse_sketch
        } else {
            scene_script::parse
        };
        parse(src).unwrap_or_else(|errors| panic!("{name}:\n{errors}"))
    }

    #[test]
    fn a_scene_without_a_file_in_the_language_plays_in_english() {
        assert_eq!(source("A-incontinence.scene", "english"), "english");
        assert_eq!(source("default.scene", "english"), "english");
        in_korean();
        assert_eq!(source("A-incontinence.scene", "english"), "english");
        assert_ne!(source("default.scene", "english"), "english");
    }

    #[test]
    fn every_scene_a_release_carries_has_a_korean_file() {
        for (name, _) in KOREAN {
            english(name);
        }
        for (name, _) in SCENES.iter().chain(&SKETCHES) {
            // The two that swear are only in test and debug builds.
            let swears = name.starts_with("A-") || name.starts_with("B-");
            assert!(
                swears || KOREAN.iter().any(|(korean, _)| korean == name),
                "{name} has no Korean file"
            );
        }
    }

    #[test]
    fn the_words_fill_in_each_language() {
        let removed = fill(ENGLISH.removed, &[("boss", "Jay"), ("title", "Room")]);
        assert_eq!(removed, "Jay removed you from \u{201c}Room\u{201d}");
        let blocked = fill(KOREAN_WORDS.blocked_field, &[("boss", "Jay")]);
        assert_eq!(blocked, "Jay님에게 메시지를 보낼 수 없습니다.");
        let score = "{hex}, {secs}, {typos}";
        assert_eq!(
            scene_script::fill(score, 1.5, 27.2, 5),
            "1.5 seconds, 27 seconds, 5 typos"
        );
        in_korean();
        assert_eq!(
            scene_script::fill(score, 1.5, 27.2, 5),
            "1.5초, 27초, 오타 5개"
        );
        assert_eq!(scene_script::counted(0), "오타 없음");
        assert_eq!(scene_script::counted(1), "오타 1개");
    }

    /// A scene's commands with their times and no words, except that a
    /// `delete` is only a `delete`: a Korean syllable takes several keys.
    fn shape(script: &Script) -> Vec<String> {
        let ops = script.ops.iter().map(|op| match op {
            Op::Says {
                who, hold, label, ..
            } => format!("says {who:?} {hold:?} {label:?}"),
            Op::Cut {
                after, who, label, ..
            } => format!("cut {after} {who:?} {label:?}"),
            Op::Type { panic, .. } => format!("type {panic:?}"),
            Op::Careful { pace, .. } => format!("careful {pace}"),
            Op::Delete(_) => "delete".to_string(),
            Op::Send { slip, meant } => format!("send {slip} {}", meant.is_some()),
            Op::Autocorrect { .. } => "autocorrect".to_string(),
            Op::Status(_) => "status".to_string(),
            Op::Rename(_) => "rename".to_string(),
            Op::End { ending, text } => format!("end {ending:?} {}", text.is_some()),
            other => format!("{other:?}"),
        });
        let cheers = script.with.cheers.iter().map(|cheer| match cheer {
            Cheer::Says { who, gap, .. } => format!("cheer {who:?} {gap:?}"),
            Cheer::Status(_) => "status".to_string(),
            Cheer::Rename(_) => "rename".to_string(),
            Cheer::Pill(pill) => format!("pill {}", pill.is_some()),
            other => format!("{other:?}"),
        });
        ops.chain(cheers).collect()
    }

    #[test]
    fn a_korean_scene_has_the_commands_and_times_of_its_english_one() {
        in_korean();
        for (name, korean) in KOREAN {
            let (english, korean) = (parse(name, english(name)), parse(name, korean));
            assert_eq!(shape(&korean), shape(&english), "{name}");
            assert_eq!(korean.people.len(), english.people.len(), "{name}");
            assert_eq!(korean.group.is_some(), english.group.is_some(), "{name}");
            assert_eq!(korean.pill.is_some(), english.pill.is_some(), "{name}");
            for scene in [&english, &korean] {
                assert!(
                    scene.title.chars().count() > 1 && scene.lead.ends_with('.'),
                    "{name}"
                );
            }
            // Nothing is left in English but names and the one brand.
            let english_only = |text: &str| text.chars().any(|c| c.is_ascii_alphabetic());
            assert!(!english_only(korean.lead), "{name}: {}", korean.lead);
        }
    }

    /// What a scene's reader sees typed in each of the checks a scene gets.
    fn problems(name: &str, script: &'static Script<'static>) -> Vec<String> {
        let t = Timing::default();
        let send = super::super::versus::send_at(script.take(), true, &t);
        let mut problems = typing::check(&t, script);
        problems.extend(super::super::triumph::check(script, send, &t));
        // C and C-plus keep v3's approved 22-second "Without Hex".
        problems.retain(|p| !(name.starts_with("C-") && p.contains("runs")));
        problems
    }

    #[test]
    fn every_korean_scene_plays_in_its_window() {
        in_korean();
        for (name, src) in KOREAN
            .iter()
            .filter(|(name, _)| !name.starts_with("sketch-"))
        {
            let script: &'static Script = Box::leak(Box::new(parse(name, src)));
            assert_eq!(problems(name, script), Vec::<String>::new(), "{name}");
            let scene = Scene::play(&Timing::default(), script);
            assert!(scene.removed(scene.duration()), "{name} ends cut off");
        }
    }

    /// The draft in the field after every key, and what went out.
    fn typed_in_korean(name: &str) -> (Vec<String>, Vec<String>, usize) {
        in_korean();
        let src = KOREAN.iter().find(|(n, _)| *n == name).unwrap().1;
        let script: &'static Script = Box::leak(Box::new(parse(name, src)));
        let scene = Scene::play(&Timing::default(), script);
        let drafts = scene.strokes().iter().map(|s| s.text.clone()).collect();
        let sent = scene
            .lines()
            .iter()
            .filter(|line| line.who == Who::You)
            .map(|line| line.text.clone())
            .collect();
        (drafts, sent, scene.typos())
    }

    #[test]
    fn the_typos_in_korean_are_real_hangul_mistakes() {
        let (drafts, sent, typos) = typed_in_korean("default.scene");
        assert_eq!(
            sent,
            [
                "ㅔㄴ, 다 망쳤습니다",
                "아 맙소사 *마쳣",
                "넵",
                "죄송 방귀 손이 꼬여서",
                "정말 실금했습니다",
            ]
        );
        // The same five as the English scene counts.
        assert_eq!(typos, 5);
        // The keys build the syllables up, and a delete takes one jamo off.
        let has = |draft: &str| drafts.iter().any(|d| d == draft);
        for step in [
            "ㅈ",
            "ㅔ",
            "ㅔㄴ",
            "ㅔㄴ, 다 망",
            "ㅔㄴ, 다 망쳤습니당",
            "ㅔㄴ, 다 망쳤습니다",
            "정말 실례햇습니다",
            "정말 실금했습니다",
        ] {
            assert!(has(step), "{step} is never in the field: {drafts:#?}");
        }
        // The autocorrect swaps the word whole, with no key down.
        let swap = drafts
            .iter()
            .position(|d| d == "정말 실금했습니다")
            .unwrap();
        assert_eq!(drafts[swap - 1], "정말 실례햇습니다");
    }

    #[test]
    fn the_fingers_in_the_wrong_mode_type_what_the_korean_would_have() {
        // Caps Lock is the 한/영 key on a Mac: the Korean keys type Latin.
        let (_, sent, _) = typed_in_korean("default.scene");
        assert!(sent.len() == 5);
        assert_eq!(english_mode("저 오줌 안 쌌어"), "wj dhwna dks TkTdj");
        let src = KOREAN
            .iter()
            .find(|(n, _)| *n == "default.scene")
            .unwrap()
            .1;
        assert!(src.contains("type    wj dhwna dks TkTdj [panic 1]"));
        let (_, sent, _) = typed_in_korean("sketch-family-group.scene");
        for (meant, typed) in [
            ("제가 다 챙겨 갈게요", sent[1].as_str()),
            ("왜요", sent[2].as_str()),
            ("죄송해요 할머니", sent[3].as_str()),
        ] {
            assert_eq!(english_mode(meant), typed);
        }
    }
}
