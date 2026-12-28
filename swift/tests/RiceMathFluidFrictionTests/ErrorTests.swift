import XCTest
@testable import RiceMathFluidFriction

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheInput() {
        XCTAssertThrowsError(try FluidFriction.colebrook(re: -1.0, ed: 0.0)) { error in
            let e = error as? FluidFrictionError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.inputIndex, 0)
            XCTAssertEqual(e?.kindName, "invalid_input")
        }
        XCTAssertThrowsError(try FluidFriction.colebrook(re: 1e5, ed: -1.0)) { error in
            XCTAssertEqual((error as? FluidFrictionError)?.inputIndex, 1)
        }
    }

    func testFloatFormThrows() {
        XCTAssertThrowsError(try FluidFriction.colebrook(re: Float(-1), ed: Float(0))) { error in
            XCTAssertEqual((error as? FluidFrictionError)?.kind, .invalidInput)
        }
    }

    func testBadStdDev() {
        XCTAssertThrowsError(
            try FluidFriction.colebrook(re: Measured(1e5, stdDev: -1), ed: Measured(1e-4))
        ) { error in
            XCTAssertEqual((error as? FluidFrictionError)?.kind, .badStdDev)
        }
        XCTAssertThrowsError(
            try FluidFriction.colebrookPropagate(x: [1e5, 1e-4], stdDev: [0, -1])
        ) { error in
            XCTAssertEqual((error as? FluidFrictionError)?.kind, .badStdDev)
        }
    }

    func testBadCorrelation() {
        XCTAssertThrowsError(
            try FluidFriction.colebrookPropagate(x: [1e5, 1e-4], stdDev: [1, 1e-6], correlation: [1, 0])
        ) { error in
            XCTAssertEqual((error as? FluidFrictionError)?.kind, .badCorrelation)
        }
        XCTAssertThrowsError(
            try FluidFriction.colebrookPropagate(
                x: [1e5, 1e-4], stdDev: [1, 1e-6], correlation: [1, 5, 5, 1])
        ) { error in
            XCTAssertEqual((error as? FluidFrictionError)?.kind, .badCorrelation)
        }
    }

    func testEmptyArraysThrow() {
        XCTAssertThrowsError(try FluidFriction.colebrookPropagate(x: [Double](), stdDev: [Double]()))
    }

    func testWholePipeAndNote() throws {
        let r = try FluidFriction.pipePressureDrop(
            volumeFlow: 0.01, density: 1000, viscosity: 1e-3, diameter: 0.1,
            roughness: 1e-5, length: 10, gravity: 9.81)
        XCTAssertEqual(r.regime, .turbulent)
        XCTAssertGreaterThan(r.pressureDrop, 0)
        let m = try FluidFriction.colebrook(re: Measured(1e5, stdDev: 1e3), ed: Measured(1e-4, stdDev: 1e-5))
        XCTAssertTrue(m.available)
        XCTAssertEqual(m.note, "")
        XCTAssertGreaterThan(m.stdDev, 0)
    }
}
