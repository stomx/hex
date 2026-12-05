//! Clean up what I say's strings in the languages whose tables live
//! beside the main one.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Clean up what I say", "Nettoyer ce que je dis"),
    ("Clean up what I say v2", "Nettoyer ce que je dis v2"),
    (
        "Removes ums, repeats, and self-corrections in English, and writes spoken numbers, emails, and links as text",
        "Retire en anglais les « um », les répétitions et les autocorrections, et écrit en texte les nombres, e-mails et liens prononcés",
    ),
    (
        "Test the next cleanup model on English dictations, which also writes spoken numbers, emails, and links as text, from a model folder on this computer",
        "Testez le prochain modèle de nettoyage sur les dictées en anglais, qui écrit aussi en texte les nombres, e-mails et liens prononcés, depuis un dossier de modèle sur cet ordinateur",
    ),
    (
        "Remove ums, repeats, and things you correct out loud from English dictations, with a small model on this Mac that never adds a word",
        "Retire des dictées en anglais les « um », les répétitions et ce que vous corrigez à voix haute, avec un petit modèle sur ce Mac qui n'ajoute jamais un mot",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Clean up what I say", "Limpar o que eu digo"),
    ("Clean up what I say v2", "Limpar o que eu digo v2"),
    (
        "Removes ums, repeats, and self-corrections in English, and writes spoken numbers, emails, and links as text",
        "Remove em inglês os “um”, as repetições e as autocorreções, e escreve como texto os números, e-mails e links falados",
    ),
    (
        "Test the next cleanup model on English dictations, which also writes spoken numbers, emails, and links as text, from a model folder on this computer",
        "Teste o próximo modelo de limpeza nos ditados em inglês, que também escreve como texto os números, e-mails e links falados, a partir de uma pasta de modelo neste computador",
    ),
    (
        "Remove ums, repeats, and things you correct out loud from English dictations, with a small model on this Mac that never adds a word",
        "Remove dos ditados em inglês os “um”, as repetições e o que você corrige em voz alta, com um modelo pequeno neste Mac que nunca acrescenta uma palavra",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Clean up what I say", "Очищать сказанное"),
    ("Clean up what I say v2", "Очищать сказанное v2"),
    (
        "Removes ums, repeats, and self-corrections in English, and writes spoken numbers, emails, and links as text",
        "Убирает в английских диктовках «um», повторы и самоисправления, а произнесённые числа, адреса e-mail и ссылки записывает текстом",
    ),
    (
        "Test the next cleanup model on English dictations, which also writes spoken numbers, emails, and links as text, from a model folder on this computer",
        "Проверяйте следующую модель очистки на диктовках на английском: она также записывает произнесённые числа, адреса e-mail и ссылки текстом, из папки модели на этом компьютере",
    ),
    (
        "Remove ums, repeats, and things you correct out loud from English dictations, with a small model on this Mac that never adds a word",
        "Убирает из диктовок на английском «um», повторы и то, что вы поправляете вслух, с помощью небольшой модели на этом Mac, которая никогда не добавляет слов",
    ),
];

/// Hungarian, for the strings above.
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Clean up what I say", "A kimondottak megtisztítása"),
    ("Clean up what I say v2", "A kimondottak megtisztítása v2"),
    (
        "Removes ums, repeats, and self-corrections in English, and writes spoken numbers, emails, and links as text",
        "Eltávolítja az angol diktálásokból az „um”-okat, az ismétléseket és az önjavításokat, a kimondott számokat, e-mail-címeket és linkeket pedig szövegként írja",
    ),
    (
        "Test the next cleanup model on English dictations, which also writes spoken numbers, emails, and links as text, from a model folder on this computer",
        "Az angol diktálásokon kipróbálhatod a következő tisztító modellt, amely a kimondott számokat, e-mail-címeket és linkeket is szövegként írja, egy modellmappából ezen a számítógépen",
    ),
    (
        "Remove ums, repeats, and things you correct out loud from English dictations, with a small model on this Mac that never adds a word",
        "Eltávolítja az angol diktálásokból az „um”-okat, az ismétléseket és a hangosan kimondott javításokat egy kis modellel ezen a Macen, amely soha nem ad hozzá szót",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Clean up what I say", "Söylediklerimi temizle"),
    ("Clean up what I say v2", "Söylediklerimi temizle v2"),
    (
        "Removes ums, repeats, and self-corrections in English, and writes spoken numbers, emails, and links as text",
        "İngilizce diktelerde “um”ları, tekrarları ve kendi düzeltmelerinizi kaldırır; söylenen sayıları, e-postaları ve bağlantıları metin olarak yazar",
    ),
    (
        "Test the next cleanup model on English dictations, which also writes spoken numbers, emails, and links as text, from a model folder on this computer",
        "Bu bilgisayardaki bir model klasöründen, İngilizce diktelerde söylenen sayıları, e-postaları ve bağlantıları da metin olarak yazan yeni temizleme modelini deneyin",
    ),
    (
        "Remove ums, repeats, and things you correct out loud from English dictations, with a small model on this Mac that never adds a word",
        "Bu Mac'teki, hiçbir zaman kelime eklemeyen küçük bir modelle İngilizce diktelerden “um”ları, tekrarları ve sesli düzelttiğiniz şeyleri kaldırın",
    ),
];

#[rustfmt::skip]
pub(super) const KOREAN: &[(&str, &str)] = &[
    ("Clean up what I say", "내 말 정리"),
    ("Clean up what I say v2", "내 말 정리 v2"),
    ("Removes ums, repeats, and self-corrections in English, and writes spoken numbers, emails, and links as text", "영어에서 군말, 반복, 스스로 고쳐 말한 부분을 제거하고 말한 숫자, 이메일, 링크를 텍스트로 적습니다"),
    ("Test the next cleanup model on English dictations, which also writes spoken numbers, emails, and links as text, from a model folder on this computer", "이 컴퓨터의 모델 폴더에서 다음 정리 모델을 영어 받아쓰기에 시험해 봅니다. 이 모델은 말한 숫자, 이메일, 링크도 텍스트로 적습니다"),
    ("Remove ums, repeats, and things you correct out loud from English dictations, with a small model on this Mac that never adds a word", "이 Mac의 작은 모델로 영어 받아쓰기에서 군말, 반복, 소리 내어 고친 말을 제거합니다. 이 모델은 단어를 절대 추가하지 않습니다"),
];
