//! Replay the fixtures and write deterministic JSON: `validation_report` `OUTPUT_PATH`.

#[path = "../tests/common/mod.rs"]
mod common;

use std::fs::File;
use std::io::{self, BufWriter, Write};

use ricemath_fluid_friction::duct_laminar::{
    annular_hydraulic_diameter, annular_laminar_product, rectangular_hydraulic_diameter,
    rectangular_laminar_product,
};
use ricemath_fluid_friction::{
    Error, Float, LAMINAR_TRANSITION_PIPE, Method, colebrook, darcy_weisbach, friction_factor,
    friction_factor_with, one_phase_dp,
};

const PRESSURE_F64: &str = include_str!("../tests/fixtures/pressure.tsv");
const PRESSURE_F32: &str = include_str!("../tests/fixtures/pressure_f32.tsv");
const DUCT_TABLE: &str = include_str!("../tests/data/duct_laminar.tsv");

#[derive(Default)]
struct Measurement {
    rows: usize,
    no_value: usize,
    max_o_err: f64,
    max_k: f64,
    max_x_err: f64,
    band_rows: usize,
}

impl Measurement {
    fn observe<T: Float>(
        &mut self,
        result: Result<T, Error>,
        o: Option<f64>,
        x: Option<f64>,
        k: f64,
    ) -> io::Result<()> {
        self.rows += 1;
        self.max_k = self.max_k.max(k);
        let Some(o) = o else {
            self.no_value += 1;
            assert!(matches!(result, Err(Error::NoValue { .. })));
            return Ok(());
        };
        let y = result.map_err(io::Error::other)?.to_f64();
        assert!(y.is_finite() && y > 0.0);
        let eps = T::EPSILON.to_f64();
        let o_err = (y - o).abs() / (eps * o.abs());
        self.max_o_err = self.max_o_err.max(o_err);
        assert!(o_err <= k, "route O: {o_err} > {k}");
        if let Some(x) = x {
            self.max_x_err = self.max_x_err.max((y - x).abs() / x.abs());
            assert!((y - x).abs() <= k * eps * x.abs() + (x - o).abs());
        }
        Ok(())
    }

    fn merge(&mut self, other: &Self) {
        self.rows += other.rows;
        self.no_value += other.no_value;
        self.max_o_err = self.max_o_err.max(other.max_o_err);
        self.max_k = self.max_k.max(other.max_k);
        self.max_x_err = self.max_x_err.max(other.max_x_err);
        self.band_rows += other.band_rows;
    }

    fn write<T: Float>(&self, out: &mut impl Write, name: &str, last: bool) -> io::Result<()> {
        assert!(self.rows > 0, "no rows for {name}");
        let ty = if T::MANTISSA_DIGITS == 53 {
            "f64"
        } else {
            "f32"
        };
        let comma = if last { "" } else { "," };
        writeln!(
            out,
            "  {{\"function\":\"{name}\",\"type\":\"{ty}\",\"rows\":{},\"no_value\":{},\"max_o_err\":{:.3e},\"max_k\":{:.3e},\"max_x_err\":{:.3e},\"band_rows\":{}}}{comma}",
            self.rows, self.no_value, self.max_o_err, self.max_k, self.max_x_err, self.band_rows
        )
    }
}

fn friction<T: Float>(rows: &[common::Row], method: Option<Method>) -> io::Result<Measurement> {
    let name = method.map_or("friction_factor", Method::name);
    let mut report = Measurement::default();
    for row in rows.iter().filter(|r| {
        r.function == name && (method.is_none() || r.re.unwrap_or(1e5) >= LAMINAR_TRANSITION_PIPE)
    }) {
        // The rough-pipe limit has no Reynolds input; use a turbulent value for dispatch.
        let re = T::from_f64(row.re.unwrap_or(1e5));
        let ed = T::from_f64(row.ed.unwrap_or(0.0));
        let result = match method {
            Some(m) => friction_factor_with(m, re, ed),
            None => friction_factor(re, ed),
        };
        report.observe(result, row.o, row.x, row.k)?;
        if let (Some(band), true, Ok(y)) = (row.band, row.in_range, result) {
            let c = colebrook(re, ed).map_err(io::Error::other)?.to_f64();
            assert!((y.to_f64() - c).abs() <= band * c + 2.0 * row.k * T::EPSILON.to_f64() * c);
            report.band_rows += 1;
        }
    }
    Ok(report)
}

fn pressure<T: Float>() -> io::Result<Measurement> {
    let mut report = Measurement::default();
    let t = T::from_f64;
    for row in common::read_pressure::<T>() {
        let result = one_phase_dp(
            t(row.m),
            t(row.rho),
            t(row.mu),
            t(row.d),
            t(row.roughness),
            t(row.l),
        );
        report.observe(result, Some(row.dp), row.x, row.k)?;
    }
    Ok(report)
}

/// Every method through `friction_factor_with`, on the rows the per-method entries use.
fn dispatch<T: Float>(rows: &[common::Row]) -> io::Result<Measurement> {
    let mut all = Measurement::default();
    for method in Method::ALL {
        all.merge(&friction::<T>(rows, Some(method))?);
    }
    Ok(all)
}

/// Replays the pressure rows through `darcy_weisbach` with the fd and v of the row.
/// The shared reader hides those two columns outside tests, so the file is read here.
fn darcy<T: Float>() -> io::Result<Measurement> {
    let text = if T::MANTISSA_DIGITS == 53 {
        PRESSURE_F64
    } else {
        PRESSURE_F32
    };
    let mut report = Measurement::default();
    let t = T::from_f64;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let column = |name: &str| header.iter().position(|h| *h == name);
    let (Some(fd), Some(l), Some(d), Some(rho), Some(v), Some(dp), Some(x), Some(k)) = (
        column("fd"),
        column("l"),
        column("d"),
        column("rho"),
        column("v"),
        column("dp"),
        column("x"),
        column("k"),
    ) else {
        return Err(io::Error::other("pressure fixture columns"));
    };
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let num = |i: usize| {
            f.get(i)
                .and_then(|v| v.parse::<f64>().ok())
                .ok_or_else(|| io::Error::other(format!("bad pressure row {line}")))
        };
        let result = darcy_weisbach(
            t(num(fd)?),
            t(num(l)?),
            t(num(d)?),
            t(num(rho)?),
            t(num(v)?),
        );
        report.observe(result, Some(num(dp)?), num(x).ok(), num(k)?)?;
    }
    Ok(report)
}

/// Replays the rows of one function of `tests/data/duct_laminar.tsv`. The f32 type uses only
/// the rows whose inputs are exactly representable, as `tests/duct_laminar.rs` does.
fn duct<T: Float>(name: &str, f: impl Fn(T, T) -> Result<T, Error>) -> io::Result<Measurement> {
    let bad = || io::Error::other("duct tolerance line");
    let rule = DUCT_TABLE
        .lines()
        .find_map(|line| line.strip_prefix("# O: "))
        .and_then(|rules| rules.split_once("; "))
        .ok_or_else(bad)?;
    let rule = if T::MANTISSA_DIGITS == 53 {
        rule.0
    } else {
        rule.1
    };
    let k: f64 = rule
        .split_whitespace()
        .next()
        .and_then(|c| c.parse().ok())
        .ok_or_else(bad)?;
    let mut report = Measurement::default();
    for line in DUCT_TABLE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let mut fields = line.split('\t');
        if fields.next() != Some(name) {
            continue;
        }
        let mut next = || fields.next().and_then(|v| v.parse::<f64>().ok());
        let (a, b, o, x) = (next(), next(), next(), next());
        let (Some(a), Some(b), Some(o), Some(x)) = (a, b, o, x) else {
            return Err(io::Error::other(format!("bad duct row {line}")));
        };
        let (ta, tb) = (T::from_f64(a), T::from_f64(b));
        if ta.to_f64().to_bits() != a.to_bits() || tb.to_f64().to_bits() != b.to_bits() {
            continue;
        }
        report.observe(f(ta, tb), Some(o), Some(x), k)?;
    }
    Ok(report)
}

fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: validation_report OUTPUT_PATH",
        )
    })?;
    let mut out = BufWriter::new(File::create(path)?);
    let f64_rows = common::read_friction(common::friction_file::<f64>());
    let f32_rows = common::read_friction(common::friction_file::<f32>());
    writeln!(out, "[")?;
    for method in Method::ALL {
        friction::<f64>(&f64_rows, Some(method))?.write::<f64>(&mut out, method.name(), false)?;
        friction::<f32>(&f32_rows, Some(method))?.write::<f32>(&mut out, method.name(), false)?;
    }
    friction::<f64>(&f64_rows, None)?.write::<f64>(&mut out, "friction_factor", false)?;
    friction::<f32>(&f32_rows, None)?.write::<f32>(&mut out, "friction_factor", false)?;
    dispatch::<f64>(&f64_rows)?.write::<f64>(&mut out, "friction_factor_with", false)?;
    dispatch::<f32>(&f32_rows)?.write::<f32>(&mut out, "friction_factor_with", false)?;
    duct::<f64>("annular_hydraulic_diameter", annular_hydraulic_diameter)?.write::<f64>(
        &mut out,
        "annular_hydraulic_diameter",
        false,
    )?;
    duct::<f32>("annular_hydraulic_diameter", annular_hydraulic_diameter)?.write::<f32>(
        &mut out,
        "annular_hydraulic_diameter",
        false,
    )?;
    duct::<f64>("annular_laminar_product", |a, _| annular_laminar_product(a))?.write::<f64>(
        &mut out,
        "annular_laminar_product",
        false,
    )?;
    duct::<f32>("annular_laminar_product", |a, _| annular_laminar_product(a))?.write::<f32>(
        &mut out,
        "annular_laminar_product",
        false,
    )?;
    duct::<f64>(
        "rectangular_hydraulic_diameter",
        rectangular_hydraulic_diameter,
    )?
    .write::<f64>(&mut out, "rectangular_hydraulic_diameter", false)?;
    duct::<f32>(
        "rectangular_hydraulic_diameter",
        rectangular_hydraulic_diameter,
    )?
    .write::<f32>(&mut out, "rectangular_hydraulic_diameter", false)?;
    duct::<f64>("rectangular_laminar_product", |a, _| {
        rectangular_laminar_product(a)
    })?
    .write::<f64>(&mut out, "rectangular_laminar_product", false)?;
    duct::<f32>("rectangular_laminar_product", |a, _| {
        rectangular_laminar_product(a)
    })?
    .write::<f32>(&mut out, "rectangular_laminar_product", false)?;
    darcy::<f64>()?.write::<f64>(&mut out, "darcy_weisbach", false)?;
    darcy::<f32>()?.write::<f32>(&mut out, "darcy_weisbach", false)?;
    pressure::<f64>()?.write::<f64>(&mut out, "one_phase_dp", false)?;
    pressure::<f32>()?.write::<f32>(&mut out, "one_phase_dp", true)?;
    writeln!(out, "]")?;
    out.flush()
}
