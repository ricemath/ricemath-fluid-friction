//! Concurrent C calls must preserve the status and bits of a sequential baseline.
use ricemath_fluid_friction_capi::*;
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
enum Call {
    Method(i32, f64, f64),
    Colebrook(f64, f64),
    Clamond(f32, f32),
    Pressure(f64),
}
impl Call {
    fn run(self) -> (i32, u64) {
        let mut out = -12345.0_f64;
        let mut out32 = -12345.0_f32;
        let status = match self {
            Self::Method(method, re, ed) => {
                // SAFETY: out is an aligned, writable f64 local.
                unsafe { rm_friction_friction_factor_with(method, re, ed, &raw mut out) }
            }
            Self::Colebrook(re, ed) => {
                // SAFETY: out is an aligned, writable f64 local.
                unsafe { rm_friction_colebrook(re, ed, &raw mut out) }
            }
            Self::Clamond(re, ed) => {
                // SAFETY: out32 is an aligned, writable f32 local.
                let status = unsafe { rm_friction_clamond_f32(re, ed, &raw mut out32) };
                return (status, u64::from(out32.to_bits()));
            }
            Self::Pressure(m) => {
                // SAFETY: out is an aligned, writable f64 local.
                unsafe { rm_friction_one_phase_dp(m, 1000.0, 1e-3, 0.05, 1e-5, 10.0, &raw mut out) }
            }
        };
        (status, out.to_bits())
    }
}
#[test]
fn concurrent_calls_match_one_thread() {
    let start = Instant::now();
    let mut calls = Vec::new();
    let mut re = 3000.0;
    for _ in 0..40 {
        for ed in [0.0, 1e-6, 1e-4, 1e-2, 0.05] {
            for method in 0..34 {
                calls.push(Call::Method(method, re, ed));
            }
            calls.push(Call::Colebrook(re, ed));
            calls.push(Call::Clamond(
                <f32 as ricemath_fluid_friction::Float>::from_f64(re),
                <f32 as ricemath_fluid_friction::Float>::from_f64(ed),
            ));
        }
        re *= 1.37;
    }
    let mut m = 0.01;
    for _ in 0..20 {
        calls.push(Call::Pressure(m));
        m *= 2.0;
    }
    let expected: Vec<_> = calls.iter().map(|call| call.run()).collect();
    std::thread::scope(|scope| {
        for worker in 0..4 {
            let (calls, expected) = (&calls, &expected);
            scope.spawn(move || {
                for _ in 0..20 {
                    for offset in 0..calls.len() {
                        let i = (offset + worker * calls.len() / 4) % calls.len();
                        if let (Some(call), Some(want)) = (calls.get(i), expected.get(i)) {
                            assert_eq!(
                                call.run(),
                                *want,
                                "worker {worker}, index {i}, {call:?}"
                            );
                        }
                    }
                }
            });
        }
    });
    println!(
        "{} baseline calls, {} concurrent calls in {:.3} seconds",
        calls.len(),
        calls.len() * 80,
        start.elapsed().as_secs_f64()
    );
}
