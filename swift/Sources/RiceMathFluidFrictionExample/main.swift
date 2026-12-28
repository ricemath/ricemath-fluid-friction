import Foundation
import RiceMathFluidFriction

do {
    let dp = try FluidFriction.onePhaseDp(m: 10.0, rho: 1000.0, mu: 1e-5, d: 0.1, roughness: 0.0, l: 1.0)
    print(String(format: "pressure drop: %.4f Pa", dp))
    print(String(format: "colebrook: %.10f", try FluidFriction.colebrook(re: 1e5, ed: 1e-4)))
    let r = try FluidFriction.colebrook(re: Measured(1e5, stdDev: 1e3), ed: Measured(1e-4, stdDev: 1e-5))
    print(String(format: "measured: %.10f +/- %.10f", r.value, r.stdDev))
    print("note: " + (r.note.isEmpty ? "none" : r.note))
    _ = try FluidFriction.colebrook(re: -1.0, ed: 0.0)
} catch let e as FluidFrictionError {
    print("\(e.kind) at input \(e.inputIndex ?? -1) (\(e.kindName))")
}
