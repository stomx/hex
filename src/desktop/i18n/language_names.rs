//! The names of the languages Hex lists (`transcription::languages`), in
//! Korean, by language code. The table is keyed by code, so a language that
//! names its own languages adds a file like this one instead of a row per
//! language to every table.

/// A language's name in Korean.
pub(super) fn korean(code: &str) -> Option<&'static str> {
    Some(match code {
        "en" => "영어",
        "zh" => "중국어(만다린)",
        "yue" => "광둥어",
        "ja" => "일본어",
        "ko" => "한국어",
        "es" => "스페인어",
        "fr" => "프랑스어",
        "de" => "독일어",
        "pt" => "포르투갈어",
        "it" => "이탈리아어",
        "ar" => "아랍어",
        "hi" => "힌디어",
        "bn" => "벵골어",
        "vi" => "베트남어",
        "ru" => "러시아어",
        "uk" => "우크라이나어",
        "nl" => "네덜란드어",
        "pl" => "폴란드어",
        "tr" => "튀르키예어",
        "sv" => "스웨덴어",
        "da" => "덴마크어",
        "no" => "노르웨이어",
        "fi" => "핀란드어",
        "cs" => "체코어",
        "el" => "그리스어",
        "ro" => "루마니아어",
        "hu" => "헝가리어",
        "id" => "인도네시아어",
        "ms" => "말레이어",
        "th" => "태국어",
        "fa" => "페르시아어",
        "he" => "히브리어",
        "bg" => "불가리아어",
        "hr" => "크로아티아어",
        "et" => "에스토니아어",
        "lv" => "라트비아어",
        "lt" => "리투아니아어",
        "mt" => "몰타어",
        "sk" => "슬로바키아어",
        "sl" => "슬로베니아어",
        "mk" => "마케도니아어",
        "fil" => "필리핀어",
        "km" => "크메르어",
        "az" => "아제르바이잔어",
        "ca" => "카탈루냐어",
        "nb" => "노르웨이어(보크몰)",
        "nn" => "노르웨이어(뉘노르스크)",
        "ta" => "타밀어",
        "ur" => "우르두어",
        "la" => "라틴어",
        "mi" => "마오리어",
        "ml" => "말라얄람어",
        "cy" => "웨일스어",
        "te" => "텔루구어",
        "sr" => "세르비아어",
        "kn" => "칸나다어",
        "br" => "브르타뉴어",
        "eu" => "바스크어",
        "is" => "아이슬란드어",
        "hy" => "아르메니아어",
        "ne" => "네팔어",
        "mn" => "몽골어",
        "bs" => "보스니아어",
        "kk" => "카자흐어",
        "sq" => "알바니아어",
        "sw" => "스와힐리어",
        "gl" => "갈리시아어",
        "mr" => "마라티어",
        "pa" => "펀자브어",
        "si" => "싱할라어",
        "sn" => "쇼나어",
        "yo" => "요루바어",
        "so" => "소말리어",
        "af" => "아프리칸스어",
        "oc" => "오크어",
        "ka" => "조지아어",
        "be" => "벨라루스어",
        "tg" => "타지크어",
        "sd" => "신드어",
        "gu" => "구자라트어",
        "am" => "암하라어",
        "yi" => "이디시어",
        "lo" => "라오어",
        "uz" => "우즈베크어",
        "fo" => "페로어",
        "ht" => "아이티 크리올어",
        "ps" => "파슈토어",
        "tk" => "투르크멘어",
        "sa" => "산스크리트어",
        "lb" => "룩셈부르크어",
        "my" => "미얀마어",
        "bo" => "티베트어",
        "tl" => "타갈로그어",
        "mg" => "말라가시어",
        "as" => "아삼어",
        "tt" => "타타르어",
        "haw" => "하와이어",
        "ln" => "링갈라어",
        "ha" => "하우사어",
        "ba" => "바시키르어",
        "jw" => "자바어",
        "su" => "순다어",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::korean;
    use crate::transcription::languages::{LANGUAGES, OTHER_LANGUAGES};

    #[test]
    fn every_language_hex_lists_has_a_korean_name() {
        let mut seen = std::collections::HashSet::new();
        for (code, english) in LANGUAGES.iter().chain(OTHER_LANGUAGES) {
            if *code == crate::transcription::models::AUTO_LANGUAGE {
                continue;
            }
            let name = korean(code).unwrap_or_else(|| panic!("no Korean for {code} ({english})"));
            assert!(seen.insert(name), "{name} names two languages");
        }
    }
}
