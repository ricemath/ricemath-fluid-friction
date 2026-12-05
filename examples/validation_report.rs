//! Replay the fixtures and write deterministic JSON: `validation_report` `OUTPUT_PATH`.

#[path = "../tests/common/mod.rs"]
mod common;

use std::fs::File;
use std::io::{self, BufWriter, Write};

use ricemath_fluid_friction::{
    Error, Float, LAMINAR_TRANSITION_PIPE, Method, colebrook, friction_factor,
    friction_factor_with, one_phase_dp,
};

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
    ) {
        self.rows += 1;
        self.max_k = self.max_k.max(k);
        let Some(o) = o else {
            self.no_value += 1;
            assert!(matches!(result, Err(Error::NoValue { .. })));
            return;
        };
        let y = result
            .unwrap_or_else(|err| unreachable!("fixture must have a value: {err}"))
            .to_f64();
        assert!(y.is_finite() && y > 0.0);
        let eps = T::EPSILON.to_f64();
        let o_err = (y - o).abs() / (eps * o.abs());
        self.max_o_err = self.max_o_err.max(o_err);
        assert!(o_err <= k, "route O: {o_err} > {k}");
        if let Some(x) = x {
            self.max_x_err = self.max_x_err.max((y - x).abs() / x.abs());
            assert!((y - x).abs() <= k * eps * x.abs() + (x - o).abs());
        }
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

fn friction<T: Float>(rows: &[common::Row], method: Option<Method>) -> Measurement {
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
        report.observe(result, row.o, row.x, row.k);
        if let (Some(band), true, Ok(y)) = (row.band, row.in_range, result) {
            let c = colebrook(re, ed)
                .unwrap_or_else(|err| unreachable!("band requires Colebrook: {err}"))
                .to_f64();
            assert!((y.to_f64() - c).abs() <= band * c + 2.0 * row.k * T::EPSILON.to_f64() * c);
            report.band_rows += 1;
        }
    }
    report
}

fn pressure<T: Float>() -> Measurement {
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
        report.observe(result, Some(row.dp), row.x, row.k);
    }
    report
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
        friction::<f64>(&f64_rows, Some(method)).write::<f64>(&mut out, method.name(), false)?;
        friction::<f32>(&f32_rows, Some(method)).write::<f32>(&mut out, method.name(), false)?;
    }
    friction::<f64>(&f64_rows, None).write::<f64>(&mut out, "friction_factor", false)?;
    friction::<f32>(&f32_rows, None).write::<f32>(&mut out, "friction_factor", false)?;
    pressure::<f64>().write::<f64>(&mut out, "one_phase_dp", false)?;
    pressure::<f32>().write::<f32>(&mut out, "one_phase_dp", true)?;
    writeln!(out, "]")?;
    out.flush()
}
