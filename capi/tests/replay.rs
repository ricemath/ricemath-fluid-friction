//! Replays all C fixture values, dispatcher methods, and invalid inputs.
#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use ricemath_fluid_friction::{self as core, Error, Float, Method};
use ricemath_fluid_friction_capi::*;
use std::{collections::BTreeSet, ffi::CStr, fs, time::Instant};

fn core<T: Float>(name: &str, re: T, ed: T) -> Option<Result<T, Error>> {
    macro_rules! pairs {
        ($($f:ident;)*) => { match name {
            $(stringify!($f) => Some(core::$f(re, ed)),)*
            "laminar" => Some(core::laminar(re)),
            "blasius" => Some(core::blasius(re)),
            "prandtl_von_karman_nikuradse" => Some(core::prandtl_von_karman_nikuradse(re)),
            "von_karman" => Some(core::von_karman(ed)),
            _ => None,
        } };
    }
    pairs! {
        colebrook; clamond; moody; alshul_1952; wood_1966; churchill_1973; eck_1973;
        jain_1976; swamee_jain_1976; churchill_1977; chen_1979; round_1980;
        shacham_1980; barr_1981; zigrang_sylvester_1; zigrang_sylvester_2; haaland;
        serghides_1; serghides_2; tsal_1989; manadilli_1997; romeo_2002;
        sonnad_goudar_2006; rao_kumar_2007; buzzelli_2008; avci_karagoz_2009;
        papaevangelo_2010; brkic_2011_1; brkic_2011_2; fang_2011; friction_factor;
    }
}

fn invoke<T: Float>(call: impl FnOnce(*mut T) -> i32) -> (i32, T) {
    let mut out = T::from_f64(-12345.0);
    (call(&raw mut out), out)
}

trait Abi: Float {
    fn bits(self) -> u64;
    fn direct(name: &str, re: Self, ed: Self) -> (i32, Self);
    fn with(method: i32, re: Self, ed: Self) -> (i32, Self);
    fn pressure(p: &[Self], darcy: bool) -> (i32, Self);
}
macro_rules! abi {
    ($t:ty; $i:tt; $auto:ident; $with:ident; $dp:ident; $dw:ident) => {
        impl Abi for $t {
            fn bits(self) -> u64 {
                u64::from(self.to_bits())
            }
            fn direct(name: &str, re: Self, ed: Self) -> (i32, Self) {
                // SAFETY: invoke supplies an aligned, writable output for every C call.
                invoke(|out| unsafe {
                    if name == "friction_factor" {
                        return $auto(re, ed, out);
                    }
                    if let Some(f) = RE_ED_FUNCTIONS.iter().find(|f| f.0 == name) {
                        return (f.$i)(re, ed, out);
                    }
                    if let Some(f) = RE_FUNCTIONS.iter().find(|f| f.0 == name) {
                        return (f.$i)(re, out);
                    }
                    let f = ED_FUNCTIONS
                        .iter()
                        .find(|f| f.0 == name)
                        .expect("unknown function");
                    (f.$i)(ed, out)
                })
            }
            fn with(method: i32, re: Self, ed: Self) -> (i32, Self) {
                // SAFETY: invoke supplies an aligned, writable output.
                invoke(|out| unsafe { $with(method, re, ed, out) })
            }
            fn pressure(p: &[Self], darcy: bool) -> (i32, Self) {
                // SAFETY: invoke supplies an aligned, writable output.
                invoke(|out| unsafe {
                    if darcy {
                        $dw(p[8], p[5], p[3], p[1], p[6], out)
                    } else {
                        $dp(p[0], p[1], p[2], p[3], p[4], p[5], out)
                    }
                })
            }
        }
    };
}
abi! { f64; 1; rm_friction_friction_factor; rm_friction_friction_factor_with;
rm_friction_one_phase_dp; rm_friction_darcy_weisbach }
abi! { f32; 2; rm_friction_friction_factor_f32; rm_friction_friction_factor_with_f32;
rm_friction_one_phase_dp_f32; rm_friction_darcy_weisbach_f32 }

#[derive(Default)]
struct Replay {
    differences: Vec<String>,
    context: String,
    calls: usize,
}
impl Replay {
    fn demand(&mut self, ok: bool, message: &str) {
        if !ok {
            self.differences
                .push(format!("{}: {message}", self.context));
        }
    }
    fn check<T: Abi>(&mut self, actual: (i32, T), expected: Result<T, Error>, names: &[&str]) {
        self.calls += 1;
        let (status, out) = actual;
        let (want_status, want_bits) = match expected {
            Ok(value) => (0, value.bits()),
            Err(error) => {
                let status = match error {
                    Error::InvalidInput { name, .. } => {
                        1 + names
                            .iter()
                            .position(|n| *n == name)
                            .map_or(0, |k| 256 * (k as i32 + 1))
                    }
                    Error::NoValue { .. } => 2,
                    _ => panic!("unknown core error: {error}"),
                };
                (status, T::from_f64(-12345.0).bits())
            }
        };
        self.demand(
            status == want_status,
            &format!("status {status}, expected {want_status}"),
        );
        self.demand(
            out.bits() == want_bits,
            "output bits differ (or error wrote output)",
        );
    }
    fn oracle<T: Abi>(&mut self, actual: (i32, T), o: Option<f64>, k: f64) {
        let (status, out) = actual;
        if let Some(o) = o {
            self.demand(status == 0, "oracle expects success");
            self.demand(
                (out.to_f64() - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
                "route O tolerance exceeded",
            );
        } else {
            self.demand(status == 2, "missing oracle expects NoValue");
        }
    }
}

fn num(field: &str) -> Option<f64> {
    (field != "-").then(|| field.parse().expect("fixture number"))
}
fn rows(file: &str, columns: &str, count: usize) -> Vec<(usize, Vec<String>)> {
    let text = fs::read_to_string(format!(
        "{}/{file}",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures")
    ))
    .unwrap();
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    assert_eq!(
        lines.next().map(|(_, l)| l),
        Some(columns),
        "{file}: columns"
    );
    let rows: Vec<_> = lines
        .map(|(i, l)| (i + 1, l.split('\t').map(str::to_owned).collect()))
        .collect();
    assert_eq!(rows.len(), count, "{file}: MANIFEST row count");
    rows
}
fn parameters(name: &str) -> &'static [&'static str] {
    match name {
        "laminar" | "blasius" | "prandtl_von_karman_nikuradse" => &["re"],
        "von_karman" => &["ed"],
        _ => &["re", "ed"],
    }
}
fn replay<T: Abi>(friction: &str, pressure: &str, count: usize) {
    let start = Instant::now();
    let mut r = Replay::default();
    let mut seen = BTreeSet::new();
    let methods: Vec<_> = (0..34)
        .map(|id| {
            // SAFETY: method_name returns a static nul-terminated C string.
            let name = unsafe { CStr::from_ptr(rm_friction_method_name(id)) }
                .to_str()
                .unwrap();
            let method = *Method::ALL
                .iter()
                .find(|m| m.name() == name)
                .expect("core method name");
            (name, id, method)
        })
        .collect();
    for (line, f) in rows(
        friction,
        "function\tre\ted\tin_range\to\to_dec\tx\tk\tband\tmono",
        count,
    ) {
        let name = f[0].as_str();
        r.context = format!("{friction}:{line}: {name}");
        seen.insert(name.to_owned());
        let re = T::from_f64(num(&f[1]).unwrap_or(1e5));
        let ed = T::from_f64(num(&f[2]).unwrap_or(0.0));
        if let Some(expected) = core(name, re, ed) {
            let actual = T::direct(name, re, ed);
            r.check(actual, expected, parameters(name));
            r.oracle(actual, num(&f[4]), num(&f[7]).unwrap());
        } else {
            r.demand(false, "unknown fixture function");
            continue;
        }
        if name != "friction_factor" {
            let (_, id, method) = methods.iter().find(|m| m.0 == name).expect("C method name");
            r.context.push_str(" dispatcher");
            r.check(
                T::with(*id, re, ed),
                core::friction_factor_with(*method, re, ed),
                &["method", "re", "ed"],
            );
        }
    }
    let names: Vec<_> = methods
        .iter()
        .map(|m| m.0)
        .chain(["friction_factor"])
        .collect();
    assert_eq!(
        seen,
        names.iter().map(|n| (*n).to_owned()).collect(),
        "{friction}: all 35 names"
    );
    for name in names {
        for &parameter in parameters(name) {
            let invalid: &[f64] = if parameter == "re" {
                &[0.0, -1.0, f64::NAN, f64::INFINITY]
            } else {
                &[-1e-3, f64::NAN, f64::INFINITY]
            };
            for &bad in invalid {
                let re = T::from_f64(if parameter == "re" { bad } else { 1e5 });
                let ed = T::from_f64(if parameter == "ed" { bad } else { 1e-4 });
                r.context = format!("{friction}: bad inputs: {name} {parameter}={bad}");
                let expected = core(name, re, ed).unwrap();
                r.demand(
                    matches!(expected, Err(Error::InvalidInput { name, .. }) if name == parameter),
                    "core must reject named input",
                );
                r.check(T::direct(name, re, ed), expected, parameters(name));
            }
        }
    }
    for (line, f) in rows(
        pressure,
        "m\trho\tmu\td\troughness\tl\tv\tre\tfd\tdp\tdp_dec\tx\tk",
        129,
    ) {
        let p: Vec<T> = f.iter().map(|s| T::from_f64(num(s).unwrap())).collect();
        for darcy in [false, true] {
            let (name, expected, names) = if darcy {
                (
                    "darcy_weisbach",
                    core::darcy_weisbach(p[8], p[5], p[3], p[1], p[6]),
                    &["fd", "l", "d", "rho", "v"][..],
                )
            } else {
                (
                    "one_phase_dp",
                    core::one_phase_dp(p[0], p[1], p[2], p[3], p[4], p[5]),
                    &["m", "rho", "mu", "d", "roughness", "l"][..],
                )
            };
            r.context = format!("{pressure}:{line}: {name}");
            let actual = T::pressure(&p, darcy);
            r.check(actual, expected, names);
            r.oracle(actual, num(&f[9]), num(&f[12]).unwrap());
        }
    }
    println!(
        "{friction}: {} C value calls in {:.3} seconds",
        r.calls,
        start.elapsed().as_secs_f64()
    );
    assert!(r.differences.is_empty(), "{}", r.differences.join("\n"));
}
#[test]
fn replay_f64() {
    replay::<f64>("friction.tsv", "pressure.tsv", 4472);
}
#[test]
fn replay_f32() {
    replay::<f32>("friction_f32.tsv", "pressure_f32.tsv", 4470);
}
