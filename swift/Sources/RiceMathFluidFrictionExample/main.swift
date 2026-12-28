import RiceMathFluidFriction

do {
    let dp = try FluidFriction.onePhaseDp(m: 10.0, rho: 1000.0, mu: 1e-5, d: 0.1, roughness: 0.0, l: 1.0)
    print("pressure drop: \(format(dp, 4)) Pa")
    print("colebrook: \(format(try FluidFriction.colebrook(re: 1e5, ed: 1e-4), 10))")
    let r = try FluidFriction.colebrook(re: Measured(1e5, stdDev: 1e3), ed: Measured(1e-4, stdDev: 1e-5))
    print("measured: \(format(r.value, 10)) +/- \(format(r.stdDev, 10))")
    print("note: \(r.note.isEmpty ? "none" : r.note)")
    _ = try FluidFriction.colebrook(re: -1.0, ed: 0.0)
} catch let e as FluidFrictionError {
    print("\(e.kind) at input \(e.inputIndex ?? -1) (\(e.kindName))")
}

func format(_ x: Double, _ digits: Int) -> String {
    let scale = Double(sign: .plus, exponent: 0, significand: 1) * pow10(digits)
    let n = Int((x * scale).rounded())
    let whole = n / Int(scale)
    let frac = String(n % Int(scale))
    return "\(whole)." + String(repeating: "0", count: digits - frac.count) + frac
}

func pow10(_ n: Int) -> Double {
    var r = 1.0
    for _ in 0..<n { r *= 10 }
    return r
}
