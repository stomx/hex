import SwiftUI

/// A wrapping sentence that, in Korean, breaks its lines only between words.
///
/// iOS may break a Korean line between any two syllables of a word, even with
/// `lineBreakStrategy = .hangulWordPriority` or joiners between them (`보관` / `하며`,
/// `포함` / `되지`). Korean separates its words with spaces, and CSS's `word-break: keep-all`
/// breaks only there: in Korean each word is its own unbreakable `Text`, laid out in lines that
/// break only at the spaces. Every other language, and text without Hangul, is one `Text`
/// as before. Fonts and colors come from the environment, as for `Text`.
struct KeepAllText: View {
    let text: String
    var locale: Locale = .hexInterface

    init(_ text: String, locale: Locale = .hexInterface) {
        self.text = text
        self.locale = locale
    }

    var body: some View {
        if let words = KeepAllText.words(of: text, locale: locale) {
            KeepAllLayout {
                // Measure a space, and the distance between lines, as the font draws them.
                Text(verbatim: "가 가").hidden()
                Text(verbatim: "가가").hidden()
                Text(verbatim: "가\n가").hidden()
                ForEach(Array(words.enumerated()), id: \.offset) { _, word in
                    Text(verbatim: word).fixedSize()
                }
            }
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(Text(verbatim: text))
        } else {
            Text(verbatim: text)
        }
    }

    /// The space-separated words `text` wraps between, or nil when it isn't Korean wrapping:
    /// another interface language, text without Hangul, or a line break of its own.
    static func words(of text: String, locale: Locale) -> [String]? {
        guard locale.isKorean,
              text.unicodeScalars.contains(where: \.isHangulSyllable),
              !text.contains(where: \.isNewline)
        else { return nil }
        return text.split(separator: " ").map(String.init)
    }
}

private extension Unicode.Scalar {
    var isHangulSyllable: Bool { (0xAC00...0xD7A3).contains(value) }
}

/// Lines of words, left-aligned, that break only between words, spaced as a wrapped `Text`'s
/// lines are. The first three subviews measure a space and the line pitch; the rest are the words.
private struct KeepAllLayout: Layout {
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let lines = arrange(width: proposal.width, subviews: subviews)
        let width = lines.map(\.width).max() ?? 0
        let pitch = linePitch(subviews)
        let height = lines.dropLast().reduce(0) { $0 + max($1.height, pitch) } + (lines.last?.height ?? 0)
        return CGSize(width: width, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        let pitch = linePitch(subviews)
        for subview in subviews.prefix(probes) {
            subview.place(at: bounds.origin, proposal: .unspecified)
        }
        for line in arrange(width: bounds.width, subviews: subviews) {
            var x = bounds.minX
            for (index, size) in zip(line.words, line.sizes) {
                subviews[index].place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(size))
                x += size.width + line.space
            }
            y += max(line.height, pitch)
        }
    }

    private let probes = 3

    /// How far apart a wrapped `Text` sets its lines: a line and its leading.
    private func linePitch(_ subviews: Subviews) -> CGFloat {
        guard subviews.count > probes else { return 0 }
        let two = subviews[2].sizeThatFits(.unspecified).height
        let one = subviews[1].sizeThatFits(.unspecified).height
        return max(one, two - one)
    }

    private struct Line {
        var words: [Int] = []
        var sizes: [CGSize] = []
        var width: CGFloat = 0
        var height: CGFloat = 0
        var space: CGFloat = 0
    }

    private func arrange(width: CGFloat?, subviews: Subviews) -> [Line] {
        guard subviews.count > probes else { return [] }
        let space = max(0, subviews[0].sizeThatFits(.unspecified).width - subviews[1].sizeThatFits(.unspecified).width)
        let limit = width ?? .infinity
        var lines: [Line] = []
        var line = Line(space: space)
        for index in subviews.indices.dropFirst(probes) {
            let size = subviews[index].sizeThatFits(.unspecified)
            let needed = line.words.isEmpty ? size.width : line.width + space + size.width
            if !line.words.isEmpty, needed > limit + 0.5 {
                lines.append(line)
                line = Line(space: space)
            }
            line.width = line.words.isEmpty ? size.width : line.width + space + size.width
            line.words.append(index)
            line.sizes.append(size)
            line.height = max(line.height, size.height)
        }
        lines.append(line)
        return lines
    }
}
