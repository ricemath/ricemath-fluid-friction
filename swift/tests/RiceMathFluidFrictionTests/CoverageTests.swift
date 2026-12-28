import Foundation
import XCTest
@testable import RiceMathFluidFriction

final class CoverageTests: XCTestCase {
    /// The names of the C functions in the two headers, read when the test runs.
    func headerNames() throws -> [String] {
        var names = Set<String>()
        let pat = try NSRegularExpression(
            pattern: "^[A-Za-z_][\\w \\*]*?\\brm_friction_(\\w+)\\(", options: [.anchorsMatchLines])
        for file in ["ricemath_fluid_friction.h", "ricemath_fluid_friction_uncertain.h"] {
            let text = try readLines("capi/include/" + file).joined(separator: "\n")
            let all = NSRange(text.startIndex..., in: text)
            for m in pat.matches(in: text, range: all) {
                names.insert(String(text[Range(m.range(at: 1), in: text)!]))
            }
        }
        return names.sorted()
    }

    func testEveryFunctionHasACallOrALine() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the headers have no function")
        let dir = repoRoot.appendingPathComponent("swift/Sources/RiceMathFluidFriction")
        var source = ""
        for f in try FileManager.default.contentsOfDirectory(atPath: dir.path)
        where f.hasSuffix(".swift") {
            source += try String(contentsOf: dir.appendingPathComponent(f), encoding: .utf8)
        }
        XCTAssertFalse(source.isEmpty, "the wrapper has no source")
        var absent = [String: String]()
        for line in try readLines("swift/not-in-this-package.tsv") where !line.isEmpty {
            let parts = line.components(separatedBy: "\t")
            XCTAssertEqual(parts.count, 2, "not-in-this-package.tsv: bad line \(line)")
            absent[parts[0]] = parts.last
        }
        var missing = [String]()
        for name in names {
            let called = source.contains("rm_friction_\(name)(")
            if absent[name] != nil {
                XCTAssertFalse(called, "\(name) has a call and a line in not-in-this-package.tsv")
            } else if !called {
                missing.append(name)
            }
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line for: \(missing)")
        for name in absent.keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name): no such function")
            XCTAssertFalse((absent[name] ?? "").isEmpty, "no reason for \(name)")
        }
    }

    func testMethodsMatchTheLibrary() throws {
        XCTAssertEqual(FluidFriction.methodCount(), Method.allCases.count)
        for m in Method.allCases {
            XCTAssertFalse(FluidFriction.methodName(method: m).isEmpty)
        }
        XCTAssertFalse(FluidFriction.version().isEmpty)
        XCTAssertEqual(FluidFriction.laminarTransitionPipe(), 2040.0)
    }
}
