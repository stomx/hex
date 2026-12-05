//! Labs › Voice isolation's strings in the languages whose tables live
//! beside the main one: dictation through Apple's voice processing.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Voice isolation", "Isolement de la voix"),
    (
        "Record dictation through Apple's voice processing so Mic Mode can turn on Voice Isolation and cut background noise.",
        "Dictez via le traitement vocal d’Apple pour que le mode Micro puisse activer l’isolement de la voix et réduire le bruit de fond.",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Voice isolation", "Isolamento de voz"),
    (
        "Record dictation through Apple's voice processing so Mic Mode can turn on Voice Isolation and cut background noise.",
        "Grave o ditado pelo processamento de voz da Apple para que o Modo Microfone possa ativar o Isolamento de Voz e reduzir o ruído de fundo.",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Voice isolation", "Изоляция голоса"),
    (
        "Record dictation through Apple's voice processing so Mic Mode can turn on Voice Isolation and cut background noise.",
        "Записывайте диктовку через обработку голоса Apple, чтобы режим микрофона мог включить «Изоляцию голоса» и уменьшить фоновый шум.",
    ),
];

/// Hungarian, for the strings above.
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Voice isolation", "Hangizoláció"),
    (
        "Record dictation through Apple's voice processing so Mic Mode can turn on Voice Isolation and cut background noise.",
        "Rögzítse a diktálást az Apple hangfeldolgozásán keresztül, hogy a Mikrofon mód bekapcsolhassa a hangizolációt és csökkenthesse a háttérzajt.",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Voice isolation", "Ses yalıtımı"),
    (
        "Record dictation through Apple's voice processing so Mic Mode can turn on Voice Isolation and cut background noise.",
        "Mikrofon Modu'nun Ses Yalıtımı'nı açıp arka plan gürültüsünü kesebilmesi için dikteyi Apple'ın ses işleme özelliğiyle kaydedin.",
    ),
];

#[rustfmt::skip]
pub(super) const KOREAN: &[(&str, &str)] = &[
    ("Voice isolation", "음성 분리"),
    ("Record dictation through Apple's voice processing so Mic Mode can turn on Voice Isolation and cut background noise.", "Apple의 음성 처리를 통해 받아쓰기를 녹음하여 마이크 모드에서 음성 분리를 켜고 배경 소음을 줄일 수 있게 합니다."),
];
