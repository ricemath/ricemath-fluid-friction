import XCTest
@testable import RiceMathFluidFriction

final class ReplayTests: XCTestCase {
    static let eps64 = 0x1p-52
    static let eps32 = 0x1p-23

    private func friction(_ file: String, _ table: [String: Plain], _ eps: Double) throws -> Int {
        var n = 0
        for r in try tsvRows("tests/fixtures/" + file) {
            let hasRe = r[1] != "-"
            let hasEd = r[2] != "-"
            let input = (hasRe ? [Double(r[1])!] : []) + (hasEd ? [Double(r[2])!] : [])
            let at = "\(file) \(r[0]) re=\(r[1]) ed=\(r[2])"
            guard let f = table[r[0]] else {
                XCTFail("\(at): no Swift call for \(r[0])")
                continue
            }
            let y: Double?
            do { y = try f(input) } catch let e as FluidFrictionError where e.kind == .noValue {
                y = nil
            }
            if r[4] == "-" {
                XCTAssertNil(y, "\(at): expected an error")
            } else {
                let o = Double(r[4])!
                let x = r[6] == "-" ? nil : Double(r[6])!
                let k = Double(r[7])!
                guard let y else { XCTFail("\(at): unexpected no value"); continue }
                XCTAssertLessThanOrEqual(abs(y - o), k * eps * abs(o), "\(at): \(y) is far from \(o)")
                if let x {
                    XCTAssertLessThanOrEqual(abs(y - x), k * eps * abs(x) + abs(x - o), "\(at): route X")
                }
            }
            n += 1
        }
        return n
    }

    func testFrictionDouble() throws {
        let n = try friction("friction.tsv", Table.plain64(), Self.eps64)
        XCTAssertGreaterThan(n, 4000)
    }

    func testFrictionFloat() throws {
        let n = try friction("friction_f32.tsv", Table.plain32(), Self.eps32)
        XCTAssertGreaterThan(n, 4000)
    }

    private func pressure(_ file: String, _ f32: Bool) throws -> Int {
        let eps = f32 ? Self.eps32 : Self.eps64
        var n = 0
        for r in try tsvRows("tests/fixtures/" + file) {
            let v = r.map { Double($0) ?? .nan }
            let dp = v[9], x = v[11], k = v[12]
            var got = [Double]()
            if f32 {
                let g = v.map { Float($0) }
                got.append(Double(try FluidFriction.onePhaseDp(m: g[0], rho: g[1], mu: g[2], d: g[3], roughness: g[4], l: g[5])))
                got.append(Double(try FluidFriction.darcyWeisbach(fd: g[8], l: g[5], d: g[3], rho: g[1], v: g[6])))
            } else {
                got.append(try FluidFriction.onePhaseDp(m: v[0], rho: v[1], mu: v[2], d: v[3], roughness: v[4], l: v[5]))
                got.append(try FluidFriction.darcyWeisbach(fd: v[8], l: v[5], d: v[3], rho: v[1], v: v[6]))
            }
            for y in got {
                XCTAssertLessThanOrEqual(abs(y - dp), k * eps * abs(dp), "\(file) row \(n): \(y) vs \(dp)")
                XCTAssertLessThanOrEqual(abs(y - x), k * eps * abs(x) + abs(x - dp), "\(file) row \(n) X")
            }
            n += 1
        }
        return n
    }

    func testPressureDouble() throws { XCTAssertGreaterThan(try pressure("pressure.tsv", false), 100) }
    func testPressureFloat() throws { XCTAssertGreaterThan(try pressure("pressure_f32.tsv", true), 100) }

    /// The reference data of the uncertain calls: the Measured form and the Propagate form.
    func testUncertainReference() throws {
        let plain = Table.plain64(), meas = Table.measured(), prop = Table.propagate64()
        var replayed = 0
        var noData = [String]()
        for line in try readLines("tests/data/uncertain_reference.tsv") {
            if line.hasPrefix("#") || line.isEmpty || line.hasPrefix("function\t") { continue }
            let f = line.components(separatedBy: "\t")
            let one = f[1] == "-" || f[2] == "-"
            let x = one ? [Double(f[1] == "-" ? f[2] : f[1])!] : [Double(f[1])!, Double(f[2])!]
            guard let p = plain[f[0]], let m = meas[f[0]], let pr = prop[f[0]] else {
                if !noData.contains(f[0]) { noData.append(f[0]) }
                continue
            }
            let want = Double(f[3])!
            let a = try m(x)
            let b = try pr(x, [Double](repeating: 0, count: x.count))
            let nominal = try p(x)
            XCTAssertTrue(close(a, want, 1e-9), "\(line): measured \(a)")
            XCTAssertTrue(close(b.value, want, 1e-9), "\(line): value \(b.value)")
            XCTAssertEqual(b.stdDev, 0, "\(line): stdDev")
            XCTAssertEqual(b.value.bitPattern, nominal.bitPattern, "\(line): nominal bits")
            let w = one ? [Double(f[1] == "-" ? f[5] : f[4])!] : [Double(f[4])!, Double(f[5])!]
            XCTAssertEqual(b.gradient.count, w.count, "\(line): gradient length")
            for i in 0..<min(w.count, b.gradient.count) {
                XCTAssertTrue(close(b.gradient[i], w[i], 1e-5), "\(line): gradient \(i) \(b.gradient[i])")
            }
            var sd = [Double](repeating: 0, count: x.count)
            sd[0] = abs(x[0]) * 1e-3
            let s = try pr(x, sd)
            XCTAssertTrue(close(s.stdDev, abs(s.gradient[0]) * sd[0], 1e-9), "\(line): stdDev from gradient")
            replayed += 1
        }
        XCTAssertGreaterThanOrEqual(replayed, 40, "too few rows replayed")
        print("replay: \(replayed) uncertain rows; no replay data for a call: \(noData)")
    }

    /// Name each function that no replay file covers, with the reason. It is not a failure.
    func testNamesTheFunctionsWithNoReplayData() throws {
        var covered = Set<String>()
        for file in ["friction.tsv", "friction_f32.tsv"] {
            for r in try tsvRows("tests/fixtures/" + file) { covered.insert(r[0]) }
        }
        for r in try tsvRows("tests/data/uncertain_reference.tsv") { covered.insert(r[0]) }
        let all = Set(Table.plain64().keys).union(Table.measured().keys)
            .union(["pipe_pressure_drop", "friction_factor_with"])
        let none = all.subtracting(covered).sorted()
        print("no replay data, the data files have no row for these calls: \(none)")
    }
}
