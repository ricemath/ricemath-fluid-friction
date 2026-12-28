import XCTest
@testable import RiceMathFluidFriction

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameBits() async throws {
        let want = try FluidFriction.colebrook(re: 1e5, ed: 1e-4)
        let results = await withTaskGroup(of: [UInt64].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var bits = [UInt64]()
                    for _ in 0..<2000 {
                        let v = (try? FluidFriction.colebrook(re: 1e5, ed: 1e-4)) ?? .nan
                        let u = try? FluidFriction.colebrook(
                            re: Measured(1e5, stdDev: 1e3), ed: Measured(1e-4, stdDev: 1e-5))
                        bits.append(v.bitPattern)
                        bits.append(u?.value.bitPattern ?? 0)
                    }
                    return bits
                }
            }
            var all = [[UInt64]]()
            for await r in group { all.append(r) }
            return all
        }
        XCTAssertEqual(results.count, 4)
        for r in results {
            XCTAssertEqual(r.count, 4000)
            for (i, b) in r.enumerated() {
                XCTAssertEqual(b, want.bitPattern, "thread result \(i)")
            }
        }
    }
}
