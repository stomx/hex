import XCTest
@testable import HEX

final class HexThemeTests: XCTestCase {
    private let english = Locale(identifier: "en")
    private let korean = Locale(identifier: "ko")

    func testRemainingTimeKeepsTheEnglishAbbreviations() {
        let cases: [(TimeInterval, String)] = [
            (0, "0:00"), (45, "0:45"), (89, "1:29"),
            (90, "2m"), (300, "5m"), (900, "15m"), (3_540, "59m"), (3_599, "60m"),
            (3_600, "1h"), (5_400, "1h 30m"), (3_660, "1h 1m"), (36_300, "10h 5m"),
        ]
        for (seconds, expected) in cases {
            XCTAssertEqual(HexTheme.formatRemaining(seconds, locale: english), expected, "\(seconds) s")
        }
    }

    func testRemainingTimeRoundsAsBefore() {
        // Up to the next whole second, then up to the next whole minute (hours drop the odd minute's seconds).
        XCTAssertEqual(HexTheme.formatRemaining(14.2 * 60, locale: english), "15m")
        XCTAssertEqual(HexTheme.formatRemaining(60.2, locale: english), "1:01")
        XCTAssertEqual(HexTheme.formatRemaining(3_600 + 59, locale: english), "1h")
    }

    func testRemainingTimeStaysEnglishInEveryLanguageButKorean() {
        for identifier in ["zh-Hans", "de", "ja", "tr"] {
            let locale = Locale(identifier: identifier)
            XCTAssertEqual(HexTheme.formatRemaining(900, locale: locale), "15m", identifier)
            XCTAssertEqual(HexTheme.formatRemaining(5_400, locale: locale), "1h 30m", identifier)
            XCTAssertEqual(HexTheme.formatRemaining(3_600, locale: locale), "1h", identifier)
        }
    }

    func testRemainingTimeFollowsTheKoreanInterface() {
        XCTAssertEqual(HexTheme.formatRemaining(900, locale: korean), "15분")
        XCTAssertEqual(HexTheme.formatRemaining(3_600, locale: korean), "1시간")
        XCTAssertEqual(HexTheme.formatRemaining(5_400, locale: korean), "1시간 30분")
        XCTAssertEqual(HexTheme.formatRemaining(75, locale: korean), "1:15")
    }

    func testKoreanOnlyWordsStayEnglishInEveryOtherLanguage() {
        for identifier in ["en", "zh-Hans", "de", "ja", "tr"] {
            let locale = Locale(identifier: identifier)
            XCTAssertEqual(koreanOnly("완료", english: "Done", locale: locale), "Done", identifier)
        }
        XCTAssertEqual(koreanOnly("완료", english: "Done", locale: korean), "완료")
        XCTAssertTrue(korean.isKorean)
        XCTAssertFalse(Locale(identifier: "zh-Hans").isKorean)
    }
}
