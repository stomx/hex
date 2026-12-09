//! The practice game's messages in Korean: the same nine themes in the
//! same order, each a little worse than the one before, with the jokes
//! written for Korean (a family 단톡방, a 소개팅, 집주인 아저씨). Every
//! answer the story gives is Korean too.

use super::super::super::cards::{App, Notice};
use super::super::super::fixture::Take;
use super::{Theme, line, messages};

/// A Slack message; Korean Slack's field asks for a reply in the thread.
const fn slack(
    key: &'static str,
    from: &'static str,
    place: &'static str,
    body: &'static str,
) -> Notice {
    Notice {
        key,
        app: App::Slack,
        from,
        person: None,
        place: Some(place),
        body,
        field: "스레드에 답글 달기",
    }
}

pub(super) const THEMES: [Theme; 9] = [
    // The neighbor.
    [
        line(
            messages(
                "milk",
                "옆집 민수",
                "마트 근처예요? 우유 하나만 사다 줄 수 있어요?",
            ),
            &Take {
                updates: &[
                    (0.25, "네,"),
                    (0.45, "네, 오트밀크랑"),
                    (0.62, "네, 오트밀크랑 일반 우유"),
                    (0.85, "네, 오트밀크랑 일반 우유 중 뭐로 살까요?"),
                    (1.05, "네, 오트밀크랑 일반 우유 중 뭐로 살까요? 10분"),
                    (1.2, "네, 오트밀크랑 일반 우유 중 뭐로 살까요? 10분 뒤에"),
                    (
                        1.42,
                        "네, 오트밀크랑 일반 우유 중 뭐로 살까요? 10분 뒤에 갈게요.",
                    ),
                ],
                release: 1.6,
            },
            0.5,
        ),
        line(
            messages(
                "eggs",
                "옆집 민수",
                "계란도요. 그리고 사다리도. 이유는 묻지 마요",
            ),
            &Take {
                updates: &[(0.3, "그래도"), (0.55, "그래도 물어볼게요.")],
                release: 0.8,
            },
            0.65,
        ),
        line(
            messages(
                "goose",
                "옆집 민수",
                "알겠어요. 거위가 또 지붕에 올라갔어요",
            ),
            &Take {
                updates: &[
                    (0.3, "거위한테"),
                    (0.5, "거위한테 저"),
                    (0.8, "거위한테 저 간다고 전해요."),
                ],
                release: 1.05,
            },
            0.92,
        ),
    ],
    // The work Slack spiral.
    [
        line(
            slack(
                "sync",
                "Priya",
                "#general",
                "스탠드업 전에 5분만 싱크할 수 있어요?",
            ),
            &Take {
                updates: &[(0.3, "네,"), (0.65, "네, 5분이요.")],
                release: 0.9,
            },
            0.5,
        ),
        line(
            slack(
                "offsite",
                "Priya",
                "#general",
                "수정: 5분 싱크가 이틀짜리 워크숍이 됐어요",
            ),
            &Take {
                updates: &[(0.3, "간식"), (0.6, "간식 챙겨 갈게요.")],
                release: 0.85,
            },
            0.65,
        ),
        line(
            slack(
                "canoe",
                "Priya",
                "#general",
                "워크숍은 카누에서 해요. 노트북 챙겨 오세요",
            ),
            &Take {
                updates: &[
                    (0.3, "더"),
                    (0.55, "더 큰"),
                    (0.8, "더 큰 카누로 예약할게요."),
                ],
                release: 1.0,
            },
            0.9,
        ),
    ],
    // The family group chat.
    [
        line(
            Notice {
                place: Some("가족 단톡방"),
                ..messages("lid", "엄마", "파란 뚜껑 반찬통 누가 가져갔어?")
            },
            &Take {
                updates: &[(0.3, "저 아니에요.")],
                release: 0.6,
            },
            0.6,
        ),
        line(
            Notice {
                place: Some("가족 단톡방"),
                ..messages("heirloom", "엄마", "아빠가 그거 이제 우리 집 가보래")
            },
            &Take {
                updates: &[(0.3, "그냥"), (0.5, "그냥 뚜껑이에요.")],
                release: 0.75,
            },
            0.7,
        ),
        line(
            Notice {
                place: Some("가족 단톡방"),
                ..messages(
                    "christmas",
                    "엄마",
                    "뚜껑이 돌아올 때까지 크리스마스는 취소야",
                )
            },
            &Take {
                updates: &[
                    (0.3, "뚜껑이"),
                    (0.55, "뚜껑이 집으로"),
                    (0.8, "뚜껑이 집으로 가고 있어요."),
                ],
                release: 1.0,
            },
            0.92,
        ),
    ],
    // The landlord.
    [
        line(
            messages(
                "alarm",
                "김 사장님 · 집주인",
                "화요일에 화재경보기 점검하러 들를게요",
            ),
            &Take {
                updates: &[(0.3, "화요일"), (0.55, "화요일 좋아요.")],
                release: 0.8,
            },
            0.5,
        ),
        line(
            messages(
                "cousin",
                "김 사장님 · 집주인",
                "사촌도 같이 가요. 배관공 비슷한 사람이에요",
            ),
            &Take {
                updates: &[(0.3, "비슷한 사람이요?")],
                release: 0.6,
            },
            0.8,
        ),
        line(
            messages(
                "boiler",
                "김 사장님 · 집주인",
                "좋은 소식, 사촌이 이제 그 집 보일러에 살아요",
            ),
            &Take {
                updates: &[(0.3, "사촌분,"), (0.55, "사촌분, 입주 축하해요.")],
                release: 0.85,
            },
            0.9,
        ),
    ],
    // The dating app.
    [
        line(
            messages(
                "coffee",
                "지안 · 소개팅",
                "안녕하세요! 토요일 커피 약속 그대로죠?",
            ),
            &Take {
                updates: &[(0.3, "너무"), (0.5, "너무 기대돼요.")],
                release: 0.75,
            },
            0.5,
        ),
        line(
            messages(
                "vet",
                "지안 · 소개팅",
                "저희 엄마도 오세요. 인상 좀 보시겠대요",
            ),
            &Take {
                updates: &[
                    (0.3, "저 괜찮은"),
                    (0.6, "저 괜찮은 사람이라고 전해 주세요."),
                ],
                release: 0.85,
            },
            0.65,
        ),
        line(
            messages(
                "venue",
                "지안 · 소개팅",
                "엄마가 식장을 잡으셨어요. 두 시에 약혼해요",
            ),
            &Take {
                updates: &[
                    (0.3, "혹시"),
                    (0.55, "혹시 두"),
                    (0.8, "혹시 두 시 반은 어때요?"),
                ],
                release: 1.0,
            },
            0.92,
        ),
    ],
    // The group project.
    [
        line(
            slack("slides", "Tom", "#group-4", "혹시 발표 자료 시작한 사람?"),
            &Take {
                updates: &[(0.3, "아직이요.")],
                release: 0.6,
            },
            0.55,
        ),
        line(
            slack(
                "one-slide",
                "Tom",
                "#group-4",
                "좋아 내가 시작했어. 한 장이야. 안녕이라고 써 있어",
            ),
            &Take {
                updates: &[(0.3, "시작이"), (0.5, "시작이 좋네요.")],
                release: 0.75,
            },
            0.7,
        ),
        line(
            slack(
                "airport",
                "Tom",
                "#group-4",
                "10분 뒤 발표인데 나 공항이야. 행운을 빌어",
            ),
            &Take {
                updates: &[
                    (0.3, "조심히"),
                    (0.5, "조심히 다녀와요,"),
                    (0.75, "조심히 다녀와요, Tom."),
                ],
                release: 0.95,
            },
            0.92,
        ),
    ],
    // The pet sitter.
    [
        line(
            messages(
                "judgy",
                "라일리 · 펫시터",
                "고양이 밥 줬어요! 좀 못마땅해 보이네요",
            ),
            &Take {
                updates: &[(0.3, "원래 그래요.")],
                release: 0.6,
            },
            0.6,
        ),
        line(
            messages(
                "thermostat",
                "라일리 · 펫시터",
                "고양이가 보일러 조절기를 찾았어요. 지금 32도예요",
            ),
            &Take {
                updates: &[(0.3, "추위를"), (0.5, "추위를 많이 타요.")],
                release: 0.75,
            },
            0.7,
        ),
        line(
            messages(
                "wifi",
                "라일리 · 펫시터",
                "와이파이 비밀번호를 바꿔 놓고 안 알려줘요",
            ),
            &Take {
                updates: &[(0.3, "참치"), (0.5, "참치 넣어 보세요.")],
                release: 0.7,
            },
            0.95,
        ),
    ],
    // Dad's tech support.
    [
        line(
            messages("bigger", "아빠", "글자 크게 하는 법 좀 알려줘"),
            &Take {
                updates: &[(0.3, "Command"), (0.5, "Command 키랑 플러스요.")],
                release: 0.75,
            },
            0.5,
        ),
        line(
            messages("huge", "아빠", "글자가 너무 커졌어. 화면에 한 단어씩 나와"),
            &Take {
                updates: &[(0.3, "Command"), (0.5, "Command 키랑 마이너스요.")],
                release: 0.75,
            },
            0.65,
        ),
        line(
            messages("fridge", "아빠", "뭘 눌렀더니 냉장고가 줌 회의 중이야"),
            &Take {
                updates: &[
                    (0.3, "냉장고한테"),
                    (0.5, "냉장고한테 손"),
                    (0.75, "냉장고한테 손 흔들어 주세요."),
                ],
                release: 0.95,
            },
            0.92,
        ),
    ],
    // The team.
    [
        line(
            slack(
                "dax",
                "Dax",
                "#opencode",
                "5시 전에 effect PR 좀 봐 줄 수 있어요?",
            ),
            &Take {
                updates: &[
                    (0.3, "바로"),
                    (0.45, "바로 볼게요,"),
                    (0.75, "바로 볼게요, 5분이요."),
                ],
                release: 1.0,
            },
            0.6,
        ),
        line(
            slack(
                "adam",
                "Adam",
                "#hex",
                "Hex가 내 스탠드업 내용을 피그마에 입력해 놨어요",
            ),
            &Take {
                updates: &[(0.3, "피그마가"), (0.55, "피그마가 그럴 만했네요.")],
                release: 1.05,
            },
            0.75,
        ),
        line(
            slack(
                "review",
                "Frank",
                "#hex",
                "PR이 이제 우리를 리뷰해. 변경 요청 받았어",
            ),
            &Take {
                updates: &[(0.3, "솔직히"), (0.5, "솔직히 맞는 말이네요.")],
                release: 0.75,
            },
            0.92,
        ),
    ],
];
