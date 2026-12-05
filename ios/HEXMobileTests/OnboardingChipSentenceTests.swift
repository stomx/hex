import XCTest
@testable import HEX

final class OnboardingChipSentenceTests: XCTestCase {
    private let chip = OnboardingChipSentence.marker

    func testEnglishKeepsTheTextOnBothSidesOfTheChip() {
        let parts = OnboardingChipSentence.parts(of: "Downloading \(chip) speech model")
        XCTAssertEqual(parts.before, "Downloading")
        XCTAssertEqual(parts.after, "speech model")
    }

    func testAChipThatLeadsTheSentenceLeavesNothingBeforeIt() {
        let parts = OnboardingChipSentence.parts(of: "\(chip) 음성 인식 모델 다운로드 중")
        XCTAssertEqual(parts.before, "")
        XCTAssertEqual(parts.after, "음성 인식 모델 다운로드 중")
    }

    func testAChipThatEndsTheSentenceLeavesNothingAfterIt() {
        let parts = OnboardingChipSentence.parts(of: "Speech model: \(chip)")
        XCTAssertEqual(parts.before, "Speech model:")
        XCTAssertEqual(parts.after, "")
    }

    func testAFormatWithoutTheMarkerShowsWholeBeforeTheChip() {
        let parts = OnboardingChipSentence.parts(of: "Downloading")
        XCTAssertEqual(parts.before, "Downloading")
        XCTAssertEqual(parts.after, "")
    }
}
