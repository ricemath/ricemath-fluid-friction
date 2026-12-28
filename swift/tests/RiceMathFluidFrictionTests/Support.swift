import Foundation
import XCTest

/// The root of the repository, found from the place of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Return the lines of a text file of the repository. A missing file is a failure.
func readLines(_ path: String) throws -> [String] {
    let text = try String(contentsOf: repoRoot.appendingPathComponent(path), encoding: .utf8)
    return text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
}

/// Return the data rows of a tab file: no comment, no blank line, no header line.
func tsvRows(_ path: String) throws -> [[String]] {
    try readLines(path).filter { !$0.hasPrefix("#") && !$0.isEmpty }.dropFirst()
        .map { $0.components(separatedBy: "\t") }
}

/// The relative test of the Java replay: `|a - b| <= rel * |b| + 1e-30`.
func close(_ a: Double, _ b: Double, _ rel: Double) -> Bool {
    abs(a - b) <= rel * abs(b) + 1e-30
}
