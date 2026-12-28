// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathFluidFriction

/// The name space of the functions of the library.
public enum FluidFriction {
    /// The version text of the C library.
    public static func version() -> String {
        String(cString: rm_friction_version())
    }

    /// The number of methods that the C library has.
    public static func methodCount() -> Int {
        Int(rm_friction_method_count())
    }

    /// The short text name of a method, for example `moody`.
    public static func methodName(method: Method) -> String {
        String(cString: rm_friction_method_name(method.rawValue))
    }

    /// The Reynolds number below which the flow in a round pipe counts as laminar.
    public static func laminarTransitionPipe() -> Double {
        rm_friction_laminar_transition_pipe()
    }

    /// The whole pipe in one call, in `Double`. The flow is in m^3/s.
    public static func pipePressureDrop(
        volumeFlow: Double, density: Double, viscosity: Double, diameter: Double,
        roughness: Double, length: Double, gravity: Double
    ) throws -> PipePressureDrop<Double> {
        var out = rm_pipe_pressure_drop()
        try check(rm_friction_pipe_pressure_drop(
            volumeFlow, density, viscosity, diameter, roughness, length, gravity, &out))
        return PipePressureDrop(
            velocity: out.velocity, reynolds: out.reynolds,
            relativeRoughness: out.relative_roughness, frictionFactor: out.friction_factor,
            pressureDrop: out.pressure_drop, headLoss: out.head_loss,
            pressureGradient: out.pressure_gradient, pumpingPower: out.pumping_power,
            regime: Regime(rawValue: out.regime) ?? .turbulent)
    }

    /// The whole pipe in one call, in `Float`. The flow is in m^3/s.
    public static func pipePressureDrop(
        volumeFlow: Float, density: Float, viscosity: Float, diameter: Float,
        roughness: Float, length: Float, gravity: Float
    ) throws -> PipePressureDrop<Float> {
        var out = rm_pipe_pressure_drop_f32()
        try check(rm_friction_pipe_pressure_drop_f32(
            volumeFlow, density, viscosity, diameter, roughness, length, gravity, &out))
        return PipePressureDrop(
            velocity: out.velocity, reynolds: out.reynolds,
            relativeRoughness: out.relative_roughness, frictionFactor: out.friction_factor,
            pressureDrop: out.pressure_drop, headLoss: out.head_loss,
            pressureGradient: out.pressure_gradient, pumpingPower: out.pumping_power,
            regime: Regime(rawValue: out.regime) ?? .turbulent)
    }
}

/// One of the correlations for the friction factor.
public enum Method: Int32, Sendable, CaseIterable {
    case laminar = 0
    case colebrook = 1
    case clamond = 2
    case blasius = 3
    case prandtlVonKarmanNikuradse = 4
    case vonKarman = 5
    case moody = 6
    case alshul1952 = 7
    case wood1966 = 8
    case churchill1973 = 9
    case eck1973 = 10
    case jain1976 = 11
    case swameeJain1976 = 12
    case churchill1977 = 13
    case chen1979 = 14
    case round1980 = 15
    case shacham1980 = 16
    case barr1981 = 17
    case zigrangSylvester1 = 18
    case zigrangSylvester2 = 19
    case haaland = 20
    case serghides1 = 21
    case serghides2 = 22
    case tsal1989 = 23
    case manadilli1997 = 24
    case romeo2002 = 25
    case sonnadGoudar2006 = 26
    case raoKumar2007 = 27
    case buzzelli2008 = 28
    case avciKaragoz2009 = 29
    case papaevangelo2010 = 30
    case brkic20111 = 31
    case brkic20112 = 32
    case fang2011 = 33
}

/// The flow regime that the whole pipe call reports.
public enum Regime: Int32, Sendable {
    case laminar = 0
    case turbulent = 1
}

/// The result of the whole pipe call.
public struct PipePressureDrop<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let velocity: T
    public let reynolds: T
    public let relativeRoughness: T
    public let frictionFactor: T
    public let pressureDrop: T
    public let headLoss: T
    public let pressureGradient: T
    public let pumpingPower: T
    public let regime: Regime
}

/// The reason of an error.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
    case unknownMethod = 6
    case badStdDev = 7
    case badCorrelation = 8
    case unavailable = 9
}

/// The error that a call throws when the C library rejects the input or has no value.
public struct FluidFrictionError: Error, Sendable, CustomStringConvertible {
    /// The reason.
    public let kind: ErrorKind
    /// The position of the bad input, counted from 0, or nil when no input is named.
    public let inputIndex: Int?
    /// The text name that the C library gives to the status.
    public let kindName: String
    /// The text that names `stdDev`, `correlation` or the bad input, or nil.
    public let detail: String?

    /// A short text for a report.
    public var description: String {
        let at = inputIndex.map { " at input \($0)" } ?? ""
        return "\(kindName)\(at)"
    }
}

/// A number with a standard deviation. Use 0 for an exact number.
public struct Measured: Sendable {
    public var value: Double
    public var stdDev: Double

    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// The kind of the note of a result.
public enum NoteKind: Int32, Sendable {
    case nearLimit = 1
    case unavailable = 2
}

/// The result of a call with a standard deviation.
public struct Uncertain<T: BinaryFloatingPoint & Sendable>: Sendable {
    /// The nominal value, NaN when the output is not available.
    public let value: T
    /// The standard deviation, NaN when the output is not available.
    public let stdDev: T
    /// The partial derivative of the result for each input. The Measured calls leave it empty.
    public let gradient: [T]
    /// The note code of the C library, 0 when there is nothing to report.
    public let noteCode: Int32

    /// The kind of the note, or nil when there is no note.
    public var noteKind: NoteKind? { NoteKind(rawValue: noteCode & 255) }

    /// The position of the input that the note is about, or nil.
    public var noteInput: Int? { noteCode >= 256 ? Int(noteCode >> 8) - 1 : nil }

    /// The note as a text, or an empty text when there is no note.
    public var note: String {
        guard noteCode != 0 else { return "" }
        let text = String(cString: rm_friction_note_text(noteCode & 255))
        return noteInput.map { "\(text) (input \($0))" } ?? text
    }

    /// True when the output has a value.
    public var available: Bool { noteKind != .unavailable }
}

private func fail(_ status: Int32, _ detail: String?) -> FluidFrictionError {
    let index = rm_friction_status_input(status)
    return FluidFrictionError(
        kind: ErrorKind(rawValue: rm_friction_status_kind(status)) ?? .unknownError,
        inputIndex: index >= 0 ? Int(index) : nil,
        kindName: String(cString: rm_friction_status_name(status)),
        detail: detail)
}

func check(_ status: Int32) throws {
    if status != 0 { throw fail(status, nil) }
}

func measuredResult(
    _ status: Int32, _ out: rm_measured_out, _ detail: UnsafePointer<CChar>?
) throws -> Uncertain<Double> {
    if status != 0 { throw fail(status, detail.map { String(cString: $0) }) }
    return Uncertain(value: out.value, stdDev: out.std_dev, gradient: [], noteCode: out.note)
}

typealias PropagateCall<T> = (
    UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?, UnsafeMutablePointer<T>,
    UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<T>?,
    UnsafeMutablePointer<UnsafePointer<CChar>?>
) -> Int32

func propagate<T: BinaryFloatingPoint & Sendable>(
    _ x: [T], _ stdDev: [T], _ correlation: [T]?, _ call: PropagateCall<T>
) throws -> Uncertain<T> {
    let n = x.count
    guard n > 0, stdDev.count == n else {
        throw FluidFrictionError(
            kind: .badStdDev, inputIndex: nil, kindName: "bad_std_dev",
            detail: "x and stdDev must have the same count, 1 or more")
    }
    if let c = correlation, c.count != n * n {
        throw FluidFrictionError(
            kind: .badCorrelation, inputIndex: nil, kindName: "bad_correlation",
            detail: "correlation must have count * count numbers")
    }
    var value: T = 0
    var deviation: T = 0
    var note: Int32 = 0
    var grad = [T](repeating: 0, count: n)
    var detail: UnsafePointer<CChar>?
    let status: Int32 = x.withUnsafeBufferPointer { xp in
        stdDev.withUnsafeBufferPointer { sp in
            grad.withUnsafeMutableBufferPointer { gp in
                if let c = correlation {
                    return c.withUnsafeBufferPointer { cp in
                        call(xp.baseAddress!, sp.baseAddress!, cp.baseAddress, &value,
                             &deviation, &note, gp.baseAddress, &detail)
                    }
                }
                return call(xp.baseAddress!, sp.baseAddress!, nil, &value, &deviation,
                            &note, gp.baseAddress, &detail)
            }
        }
    }
    if status != 0 { throw fail(status, detail.map { String(cString: $0) }) }
    return Uncertain(value: value, stdDev: deviation, gradient: grad, noteCode: note)
}
