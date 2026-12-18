//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! A function test calls [`replay`] once per float type with the name of the function in the
//! fixture and a closure `|re, ed| function(re, ed)` (a function of `re` only ignores `ed`, a
//! function of `ed` only ignores `re`). The helper replays every row of that function in
//! `tests/fixtures/friction.tsv` (f64) or `friction_f32.tsv` (f32) and checks each result by
//! three routes (the rules are in the fixture header; `y` is the computed value):
//!
//! - Route O (the 60-digit mpmath value `o`): `|y - o| <= k * eps * |o|`. A row with `o = -`
//!   must give `Error::NoValue`.
//! - Route X (the fluids value `x`, where the row has one): `|y - x| <= k * eps * |x| + |x - o|`.
//! - Route P (properties): `y` is finite and greater than 0; where the row has a band and
//!   `in_range = 1`, `|y - c| <= band * c + 2 * k * eps * c` with `c = colebrook(re, ed)` of this
//!   crate (an independent algorithm, written in the seed); where `mono = yes`, the value does
//!   not rise by more than `2 * k * eps * y` from one `re` to the next larger `re` along each
//!   `ed` line; and the invalid inputs `re` in {0, -1, NaN,
//!   inf} and `ed` in {-1e-3, NaN, inf} give `Error::InvalidInput` with the name of the input.
//!
//! `eps` is the machine epsilon of the type. It panics at the end with the list of every
//! failed row. [`replay_pressure`] and [`replay_darcy_weisbach`] do the same for
//! `tests/fixtures/pressure.tsv` and `pressure_f32.tsv`.
//!
use std::fs;
use std::path::PathBuf;

#[cfg(test)]
use ricemath_fluid_friction::Error;
use ricemath_fluid_friction::Float;
#[cfg(test)]
use ricemath_fluid_friction::colebrook::colebrook;

/// One data row of a friction fixture file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub function: String,
    pub re: Option<f64>,
    pub ed: Option<f64>,
    pub in_range: bool,
    pub o: Option<f64>,
    pub x: Option<f64>,
    pub k: f64,
    pub band: Option<f64>,
    pub mono: Option<bool>,
}

fn num(field: &str, line: &str) -> f64 {
    let parsed = field.parse();
    assert!(
        parsed.is_ok(),
        "bad number {field:?} in {line:?}: {parsed:?}"
    );
    parsed.unwrap_or(0.0)
}

fn opt(field: &str, line: &str) -> Option<f64> {
    (field != "-").then(|| num(field, line))
}

fn fixture_text(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let content = fs::read_to_string(&path);
    assert!(content.is_ok(), "{}: {content:?}", path.display());
    content.unwrap_or_default()
}

/// The friction fixture file of the type `T`.
pub(crate) fn friction_file<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "friction.tsv"
    } else {
        "friction_f32.tsv"
    }
}

/// Reads a friction fixture file of `tests/fixtures/` (lines starting with `#` are the header).
pub(crate) fn read_friction(name: &str) -> Vec<Row> {
    let text = fixture_text(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\tre\ted\tin_range\to\to_dec\tx\tk\tband\tmono";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let parts: Option<[&str; 10]> = f.try_into().ok();
            assert!(parts.is_some(), "{name}: bad row {line:?}");
            let [function, re, ed, in_range, o, _o_dec, x, k, band, mono] =
                parts.unwrap_or([""; 10]);
            Row {
                function: function.to_string(),
                re: opt(re, line),
                ed: opt(ed, line),
                in_range: in_range == "1",
                o: opt(o, line),
                x: opt(x, line),
                k: num(k, line),
                band: opt(band, line),
                mono: match mono {
                    "yes" => Some(true),
                    "no" => Some(false),
                    _ => None,
                },
            }
        })
        .collect()
}

/// The result of a replay.
#[derive(Debug, Default)]
#[cfg(test)]
pub(crate) struct Report {
    /// Rows replayed.
    pub rows: usize,
    /// Rows that must give `Error::NoValue` (route O `-`).
    pub no_value: usize,
    /// The largest route O error, in units of `eps * |o|`.
    pub max_o_err: f64,
    /// Rows checked against a band of Colebrook.
    pub band_rows: usize,
}

#[cfg(test)]
fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

#[cfg(test)]
fn check_invalid<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    f: &F,
    uses_re: bool,
    uses_ed: bool,
    failures: &mut Vec<String>,
) {
    let good_re = T::from_f64(1e5);
    let good_ed = T::from_f64(1e-4);
    if uses_re {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let r = f(T::from_f64(bad), good_ed);
            if !matches!(r, Err(Error::InvalidInput { name: "re", .. })) {
                failures.push(format!("P: re = {bad} gives {r:?}, not InvalidInput re"));
            }
        }
    }
    if uses_ed {
        for bad in [-1e-3, f64::NAN, f64::INFINITY] {
            let r = f(good_re, T::from_f64(bad));
            if !matches!(r, Err(Error::InvalidInput { name: "ed", .. })) {
                failures.push(format!("P: ed = {bad} gives {r:?}, not InvalidInput ed"));
            }
        }
    }
}

/// Replays every row of `function` in the friction fixture file of `T` through `f`.
#[cfg(test)]
pub(crate) fn replay<T: Float, F: Fn(T, T) -> Result<T, Error>>(function: &str, f: F) -> Report {
    let file = friction_file::<T>();
    let rows: Vec<Row> = read_friction(file)
        .into_iter()
        .filter(|r| r.function == function)
        .collect();
    assert!(!rows.is_empty(), "{file}: no rows for {function}");
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut lines: Vec<(f64, f64, f64, f64)> = Vec::new();
    for row in &rows {
        report.rows += 1;
        let re = T::from_f64(row.re.unwrap_or(1.0));
        let ed = T::from_f64(row.ed.unwrap_or(0.0));
        let at = format!("{function} re={:?} ed={:?}", row.re, row.ed);
        let result = f(re, ed);
        let Some(o) = row.o else {
            report.no_value += 1;
            if !matches!(result, Err(Error::NoValue { .. })) {
                failures.push(format!("{at}: O: expected NoValue, got {result:?}"));
            }
            continue;
        };
        let y = match result {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        if !(y.is_finite() && y > 0.0) {
            failures.push(format!("{at}: P: value {y} is not finite and positive"));
            continue;
        }
        let o_err = (y - o).abs() / (e * o.abs());
        report.max_o_err = report.max_o_err.max(o_err);
        if o_err > row.k {
            failures.push(format!(
                "{at}: O: {y:e} is {o_err:.1} eps from the oracle {o:e} (k = {})",
                row.k
            ));
        }
        if let Some(x) = row.x {
            let bound = row.k * e * x.abs() + (x - o).abs();
            if (y - x).abs() > bound {
                failures.push(format!("{at}: X: {y:e} vs fluids {x:e} (bound {bound:e})"));
            }
        }
        if let (Some(band), true) = (row.band, row.in_range) {
            report.band_rows += 1;
            match colebrook(re, ed) {
                Ok(c) => {
                    let c = c.to_f64();
                    let bound = band * c + 2.0 * row.k * e * c;
                    if (y - c).abs() > bound {
                        failures.push(format!(
                            "{at}: P: {y:e} is outside the band {band} of colebrook {c:e}"
                        ));
                    }
                }
                Err(err) => failures.push(format!("{at}: P: colebrook gives {err}")),
            }
        }
        if row.mono == Some(true) {
            lines.push((row.ed.unwrap_or(0.0), row.re.unwrap_or(0.0), y, row.k));
        }
    }
    check_monotonicity(function, &mut lines, e, &mut failures);
    let uses_re = rows.iter().any(|r| r.re.is_some());
    let uses_ed = rows.iter().any(|r| r.ed.is_some());
    check_invalid(&f, uses_re, uses_ed, &mut failures);
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}

#[cfg(test)]
fn check_monotonicity(
    function: &str,
    lines: &mut [(f64, f64, f64, f64)],
    e: f64,
    failures: &mut Vec<String>,
) {
    lines.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for w in lines.windows(2) {
        if w[0].0.partial_cmp(&w[1].0) == Some(core::cmp::Ordering::Equal)
            && w[1].2 > w[0].2 + 2.0 * w[0].3 * e * w[0].2
        {
            failures.push(format!(
                "{function} ed={}: P: value rises from re={} ({}) to re={} ({})",
                w[0].0, w[0].1, w[0].2, w[1].1, w[1].2
            ));
        }
    }
}

/// One data row of a pressure fixture file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PressureRow {
    pub m: f64,
    pub rho: f64,
    pub mu: f64,
    pub d: f64,
    pub roughness: f64,
    pub l: f64,
    #[cfg(test)]
    pub v: f64,
    #[cfg(test)]
    pub re: f64,
    #[cfg(test)]
    pub fd: f64,
    pub dp: f64,
    pub x: Option<f64>,
    pub k: f64,
}

/// Reads `tests/fixtures/pressure.tsv` (f64) or `pressure_f32.tsv` (f32).
pub(crate) fn read_pressure<T: Float>() -> Vec<PressureRow> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "pressure.tsv"
    } else {
        "pressure_f32.tsv"
    };
    let text = fixture_text(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "m\trho\tmu\td\troughness\tl\tv\tre\tfd\tdp\tdp_dec\tx\tk";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let parts: Option<[&str; 13]> = f.try_into().ok();
            assert!(parts.is_some(), "{name}: bad row {line:?}");
            let [m, rho, mu, d, roughness, l, v, re, fd, dp, _dp_dec, x, k] =
                parts.unwrap_or([""; 13]);
            #[cfg(not(test))]
            let _ = (v, re, fd);
            PressureRow {
                m: num(m, line),
                rho: num(rho, line),
                mu: num(mu, line),
                d: num(d, line),
                roughness: num(roughness, line),
                l: num(l, line),
                #[cfg(test)]
                v: num(v, line),
                #[cfg(test)]
                re: num(re, line),
                #[cfg(test)]
                fd: num(fd, line),
                dp: num(dp, line),
                x: opt(x, line),
                k: num(k, line),
            }
        })
        .collect()
}

#[cfg(test)]
fn check_dp(
    at: &str,
    result: Result<f64, Error>,
    row: &PressureRow,
    e: f64,
    failures: &mut Vec<String>,
) {
    match result {
        Ok(y) => {
            if (y - row.dp).abs() > row.k * e * row.dp {
                failures.push(format!("{at}: O: {y:e} vs oracle {:e}", row.dp));
            }
            if let Some(x) = row.x {
                if (y - x).abs() > row.k * e * x + (x - row.dp).abs() {
                    failures.push(format!("{at}: X: {y:e} vs fluids {x:e}"));
                }
            }
        }
        Err(err) => failures.push(format!("{at}: error {err}")),
    }
}

/// Replays the pressure rows through `f(m, rho, mu, d, roughness, l)` (routes O and X on `dp`).
/// Returns the number of rows.
#[cfg(test)]
pub(crate) fn replay_pressure<T: Float, F: Fn(T, T, T, T, T, T) -> Result<T, Error>>(
    f: F,
) -> usize {
    let rows = read_pressure::<T>();
    let e = eps::<T>();
    let mut failures = Vec::new();
    let t = T::from_f64;
    for row in &rows {
        let at = format!("one_phase_dp {row:?}");
        let r = f(
            t(row.m),
            t(row.rho),
            t(row.mu),
            t(row.d),
            t(row.roughness),
            t(row.l),
        );
        check_dp(&at, r.map(T::to_f64), row, e, &mut failures);
    }
    assert!(
        failures.is_empty(),
        "pressure: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    rows.len()
}

/// Replays the pressure rows through `f(fd, l, d, rho, v)`, with `fd` and `v` from the row
/// (routes O and X on `dp`). Returns the number of rows.
#[cfg(test)]
pub(crate) fn replay_darcy_weisbach<T: Float, F: Fn(T, T, T, T, T) -> Result<T, Error>>(
    f: F,
) -> usize {
    let rows = read_pressure::<T>();
    let e = eps::<T>();
    let mut failures = Vec::new();
    let t = T::from_f64;
    for row in &rows {
        let at = format!("darcy_weisbach {row:?}");
        let r = f(t(row.fd), t(row.l), t(row.d), t(row.rho), t(row.v));
        check_dp(&at, r.map(T::to_f64), row, e, &mut failures);
    }
    assert!(
        failures.is_empty(),
        "pressure: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    rows.len()
}

// Every consumer compiles the full helper module; exercise each replay entry point so
// unused helpers still have coverage in consumers that only need one fixture family.
#[test]
fn shared_replay_entry_points() {
    use ricemath_fluid_friction::{darcy_weisbach, laminar, one_phase_dp};
    let report = replay::<f64, _>("laminar", |re, _| laminar(re));
    assert!(report.rows > 0);
    assert_eq!(report.no_value, 0);
    assert!(report.max_o_err.is_finite());
    assert_eq!(report.band_rows, 0);
    assert_eq!(replay_pressure::<f64, _>(one_phase_dp), 129);
    assert_eq!(replay_darcy_weisbach::<f64, _>(darcy_weisbach), 129);
}
