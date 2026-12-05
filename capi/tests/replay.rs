//! Replays all C fixture values, dispatcher methods, and invalid inputs.
use ricemath_fluid_friction::{self as core, Error, Float, Method};
use ricemath_fluid_friction_capi::*;
use std::{collections::BTreeSet, ffi::CStr, fs};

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
    fn pressure(p: [Self; 9], darcy: bool) -> (i32, Self);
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
                    match ED_FUNCTIONS.iter().find(|f| f.0 == name) {
                        Some(f) => (f.$i)(ed, out),
                        // An unknown name gives a status the replay reports as a difference.
                        None => -1,
                    }
                })
            }
            fn with(method: i32, re: Self, ed: Self) -> (i32, Self) {
                // SAFETY: invoke supplies an aligned, writable output.
                invoke(|out| unsafe { $with(method, re, ed, out) })
            }
            fn pressure(p: [Self; 9], darcy: bool) -> (i32, Self) {
                let [m, rho, mu, d, rough, l, v, _re, fd] = p;
                // SAFETY: invoke supplies an aligned, writable output.
                invoke(|out| unsafe {
                    if darcy {
                        $dw(fd, l, d, rho, v, out)
                    } else {
                        $dp(m, rho, mu, d, rough, l, out)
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
/// Status and output bits that the C layer must give for a core result.
fn expected_pair<T: Abi>(expected: Result<T, Error>, names: &[&str]) -> Option<(i32, u64)> {
    match expected {
        Ok(value) => Some((0, value.bits())),
        Err(error) => {
            let status = match error {
                Error::InvalidInput { name, .. } => {
                    1 + names.iter().position(|n| *n == name).map_or(0, |k| {
                        i32::try_from(k + 1).map_or(i32::MAX, |step| 256 * step)
                    })
                }
                Error::NoValue { .. } => 2,
                _ => return None,
            };
            Some((status, T::from_f64(-12345.0).bits()))
        }
    }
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
        let Some((want_status, want_bits)) = expected_pair(expected, names) else {
            self.demand(false, "unknown core error");
            return;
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

/// Parses a fixture field; `-` is a missing value.
fn num(field: &str) -> Result<Option<f64>, String> {
    if field == "-" {
        return Ok(None);
    }
    field
        .parse()
        .map(Some)
        .map_err(|e| format!("fixture number {field}: {e}"))
}
/// Parses a fixture field that must hold a number.
fn req(field: &str) -> Result<f64, String> {
    num(field)?.ok_or_else(|| "missing fixture number".to_owned())
}
fn rows(file: &str, columns: &str, count: usize) -> Result<Vec<(usize, Vec<String>)>, String> {
    let text = fs::read_to_string(format!(
        "{}/{file}",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures")
    ))
    .map_err(|e| format!("{file}: {e}"))?;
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
    Ok(rows)
}
fn parameters(name: &str) -> &'static [&'static str] {
    match name {
        "laminar" | "blasius" | "prandtl_von_karman_nikuradse" => &["re"],
        "von_karman" => &["ed"],
        _ => &["re", "ed"],
    }
}
type Methods = Vec<(&'static str, i32, Method)>;
fn methods() -> Result<Methods, String> {
    (0..34)
        .map(|id| {
            // SAFETY: method_name returns a static nul-terminated C string.
            let name = unsafe { CStr::from_ptr(rm_friction_method_name(id)) }
                .to_str()
                .map_err(|e| format!("method name {id}: {e}"))?;
            let method = *Method::ALL
                .iter()
                .find(|m| m.name() == name)
                .ok_or_else(|| format!("core method name {name}"))?;
            Ok((name, id, method))
        })
        .collect()
}
fn friction_rows<T: Abi>(
    r: &mut Replay,
    methods: &Methods,
    friction: &str,
    count: usize,
) -> Result<BTreeSet<String>, String> {
    let mut seen = BTreeSet::new();
    for (line, f) in rows(
        friction,
        "function\tre\ted\tin_range\to\to_dec\tx\tk\tband\tmono",
        count,
    )? {
        let [name, re, ed, _, o, _, _, k, ..] = f.as_slice() else {
            return Err(format!("{friction}:{line}: short row"));
        };
        let name = name.as_str();
        r.context = format!("{friction}:{line}: {name}");
        seen.insert(name.to_owned());
        let re = T::from_f64(num(re)?.unwrap_or(1e5));
        let ed = T::from_f64(num(ed)?.unwrap_or(0.0));
        if let Some(expected) = core(name, re, ed) {
            let actual = T::direct(name, re, ed);
            r.check(actual, expected, parameters(name));
            r.oracle(actual, num(o)?, req(k)?);
        } else {
            r.demand(false, "unknown fixture function");
            continue;
        }
        if name != "friction_factor" {
            let Some((_, id, method)) = methods.iter().find(|m| m.0 == name) else {
                return Err(format!("C method name {name}"));
            };
            r.context.push_str(" dispatcher");
            r.check(
                T::with(*id, re, ed),
                core::friction_factor_with(*method, re, ed),
                &["method", "re", "ed"],
            );
        }
    }
    Ok(seen)
}
fn invalid_inputs<T: Abi>(r: &mut Replay, friction: &str, names: &[&str]) {
    for &name in names {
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
                let Some(expected) = core(name, re, ed) else {
                    r.demand(false, "unknown function name");
                    continue;
                };
                r.demand(
                    matches!(expected, Err(Error::InvalidInput { name, .. }) if name == parameter),
                    "core must reject named input",
                );
                r.check(T::direct(name, re, ed), expected, parameters(name));
            }
        }
    }
}
fn pressure_rows<T: Abi>(r: &mut Replay, pressure: &str) -> Result<(), String> {
    for (line, f) in rows(
        pressure,
        "m\trho\tmu\td\troughness\tl\tv\tre\tfd\tdp\tdp_dec\tx\tk",
        129,
    )? {
        let [m, rho, mu, d, rough, l, v, re, fd, dp, _, _, k] = f.as_slice() else {
            return Err(format!("{pressure}:{line}: row needs 13 columns"));
        };
        let mut p = [T::from_f64(0.0); 9];
        for (slot, field) in p.iter_mut().zip([m, rho, mu, d, rough, l, v, re, fd]) {
            *slot = T::from_f64(req(field)?);
        }
        let [m, rho, mu, d, rough, l, v, _, fd] = p;
        for darcy in [false, true] {
            let (name, expected, names) = if darcy {
                (
                    "darcy_weisbach",
                    core::darcy_weisbach(fd, l, d, rho, v),
                    &["fd", "l", "d", "rho", "v"][..],
                )
            } else {
                (
                    "one_phase_dp",
                    core::one_phase_dp(m, rho, mu, d, rough, l),
                    &["m", "rho", "mu", "d", "roughness", "l"][..],
                )
            };
            r.context = format!("{pressure}:{line}: {name}");
            let actual = T::pressure(p, darcy);
            r.check(actual, expected, names);
            r.oracle(actual, num(dp)?, req(k)?);
        }
    }
    Ok(())
}
fn replay<T: Abi>(friction: &str, pressure: &str, count: usize) -> Result<(), String> {
    let mut r = Replay::default();
    let methods = methods()?;
    let seen = friction_rows::<T>(&mut r, &methods, friction, count)?;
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
    invalid_inputs::<T>(&mut r, friction, &names);
    pressure_rows::<T>(&mut r, pressure)?;
    assert!(
        r.differences.is_empty(),
        "{friction}: {} C value calls\n{}",
        r.calls,
        r.differences.join("\n")
    );
    Ok(())
}
#[test]
fn replay_f64() -> Result<(), String> {
    replay::<f64>("friction.tsv", "pressure.tsv", 4472)
}
#[test]
fn replay_f32() -> Result<(), String> {
    replay::<f32>("friction_f32.tsv", "pressure_f32.tsv", 4470)
}
