//! Dependency-free batch measurements; each kernel runs in a fresh process.
use core::hint::black_box;
use ricemath_fluid_friction::batch::{
    batch_kernel, darcy_weisbach_batch, friction_factor_batch, friction_factor_with_batch,
};
use ricemath_fluid_friction::{
    Error, Float, Method, darcy_weisbach, friction_factor, friction_factor_with,
};
use std::io::{self, Write};
use std::process::Command;
use std::time::Instant;

type Fallible<T> = Result<T, Box<dyn core::error::Error>>;
const OVERRIDE: &str = "RICEMATH_FLUID_FRICTION_BATCH_KERNEL";
const RERUN: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";

struct Inputs<T> {
    re: Vec<T>,
    ed: Vec<T>,
    pressure: [Vec<T>; 5],
}

impl<T: Float> Inputs<T> {
    fn new(set: &str, n: u32) -> Self {
        let values = |f: fn(f64) -> f64| {
            (0..n)
                .map(|k| T::from_f64(f(f64::from(k) / f64::from(n))))
                .collect()
        };
        Self {
            re: if set == "laminar" {
                values(|x| 100.0 + 1900.0 * x)
            } else {
                values(|x| 4000.0 + 1e7 * x)
            },
            ed: values(|x| 1e-5 + 1e-3 * x),
            pressure: [
                values(|x| 0.02 + 0.01 * x),
                values(|_| 10.0),
                values(|_| 0.1),
                values(|_| 1000.0),
                values(|x| 1.0 + x),
            ],
        }
    }

    fn scalar(&self, set: &str, out: &mut [Result<T, Error>]) {
        if set == "darcy_weisbach" {
            let [fd, l, d, rho, v] = self.pressure.each_ref();
            for (((((&fd, &l), &d), &rho), &v), slot) in
                fd.iter().zip(l).zip(d).zip(rho).zip(v).zip(out)
            {
                *slot = darcy_weisbach(fd, l, d, rho, v);
            }
        } else {
            for ((&re, &ed), slot) in self.re.iter().zip(&self.ed).zip(out) {
                *slot = if set == "blasius" {
                    friction_factor_with(Method::Blasius, re, ed)
                } else {
                    friction_factor(re, ed)
                };
            }
        }
    }

    fn batch(&self, set: &str, out: &mut [Result<T, Error>]) -> Fallible<()> {
        match set {
            "blasius" => friction_factor_with_batch(Method::Blasius, &self.re, &self.ed, out)?,
            "darcy_weisbach" => {
                let [fd, l, d, rho, v] = self.pressure.each_ref();
                darcy_weisbach_batch(fd, l, d, rho, v, out)?;
            }
            _ => friction_factor_batch(&self.re, &self.ed, out)?,
        }
        Ok(())
    }
}

fn measure<T: Float>(set: &str, n: u32, runs: usize, batch: bool) -> Fallible<f64> {
    let inputs = Inputs::<T>::new(set, n);
    let mut out = vec![Ok(T::ZERO); inputs.re.len()];
    let mut expected = out.clone();
    inputs.scalar(set, &mut expected);
    let mut calculate = || -> Fallible<()> {
        if batch {
            black_box(&inputs).batch(black_box(set), black_box(&mut out))?;
        } else {
            black_box(&inputs).scalar(black_box(set), black_box(&mut out));
        }
        black_box(&out);
        Ok(())
    };
    calculate()?;
    let mut times = Vec::with_capacity(runs);
    // The warm-up above is validated before the timed calls below.
    drop(calculate);
    for (lane, (&actual, &expected)) in out.iter().zip(&expected).enumerate() {
        let bits = |x: Result<T, Error>| x.map(|v| v.to_f64().to_bits());
        if bits(actual) != bits(expected) || actual.is_err() {
            return Err(format!("{set}: unequal scalar bits at lane {lane}").into());
        }
    }
    for _ in 0..runs {
        let start = Instant::now();
        if batch {
            black_box(&inputs).batch(black_box(set), black_box(&mut out))?;
        } else {
            black_box(&inputs).scalar(black_box(set), black_box(&mut out));
        }
        black_box(&out);
        times.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(n));
    }
    times.sort_by(f64::total_cmp);
    Ok(*times.get(runs / 2).ok_or("no timing runs")?)
}

struct Row {
    set: &'static str,
    ty: &'static str,
    lanes: u32,
    time: f64,
}

fn suite(quick: bool, batch: bool) -> Fallible<Vec<Row>> {
    let mut rows = Vec::new();
    for set in ["blasius", "laminar", "clamond", "darcy_weisbach"] {
        for ty in ["f64", "f32"] {
            for lanes in if quick { [100, 1000] } else { [1000, 100_000] } {
                let runs = if quick { 3 } else { 7 };
                let time = if ty == "f64" {
                    measure::<f64>(set, lanes, runs, batch)?
                } else {
                    measure::<f32>(set, lanes, runs, batch)?
                };
                rows.push(Row {
                    set,
                    ty,
                    lanes,
                    time,
                });
            }
        }
    }
    Ok(rows)
}

fn child(quick: bool, scalar: bool) -> Fallible<(String, Vec<f64>)> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--child");
    if quick {
        command.arg("--quick");
    }
    if scalar {
        command.env(OVERRIDE, "scalar");
    } else {
        command.env_remove(OVERRIDE);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "benchmark child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let stdout = String::from_utf8(output.stdout)?;
    let mut lines = stdout.lines();
    let kernel = lines.next().ok_or("missing child kernel")?.to_owned();
    let times = lines.map(str::parse).collect::<Result<Vec<f64>, _>>()?;
    if times.len() != 16 || times.iter().any(|x| !x.is_finite() || *x <= 0.0) {
        return Err("invalid child measurements".into());
    }
    Ok((kernel, times))
}

fn features() -> String {
    let mut names = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            names.push("avx2");
        }
        if std::is_x86_feature_detected!("fma") {
            names.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        names.push("neon");
    }
    if names.is_empty() {
        names.push("none");
    }
    names.join(", ")
}

fn document(quick: bool, note: &str) -> Fallible<String> {
    use core::fmt::Write;
    let rows = suite(quick, false)?;
    let (scalar_kernel, scalar) = child(quick, true)?;
    let (kernel, simd) = child(quick, false)?;
    let mut doc =
        format!("# Benchmarks of the batch API\n\nRerun with:\n\n```sh\n{RERUN}\n```\n\n");
    doc.push_str("Each set and type (f64, f32) measures a scalar loop, batch with the scalar kernel, and batch with the SIMD kernel in nanoseconds per lane. The batch kernels run in separate child processes because selection is cached. Each way checks scalar equality bit for bit before timing. Inputs and outputs are allocated before timing.\n\n");
    writeln!(
        doc,
        "Lane counts: {}; median of {} runs per way.",
        if quick {
            "100 and 1000 (quick run)"
        } else {
            "1000 and 100000"
        },
        if quick { 3 } else { 7 }
    )?;
    doc.push_str("\nFor lane k of n, turbulent Re = 4000 + 1e7 * k / n (Blasius and Clamond), laminar Re = 100 + 1900 * k / n, and ed = 1e-5 + 1e-3 * k / n. Darcy-Weisbach uses fd = 0.02 + 0.01 * k / n, l = 10, d = 0.1, rho = 1000, v = 1 + k / n. Blasius uses friction_factor_with_batch(Method::Blasius); laminar and Clamond use friction_factor_batch; pressure uses darcy_weisbach_batch. Every Clamond lane stays scalar, showing the cost of the batch path. Only laminar, Blasius and Darcy-Weisbach lanes use vector code: the libm methods stay scalar for equal bits.\n\n");
    writeln!(
        doc,
        "Machine: {}, {} logical CPUs, features: {}, kernel: {kernel}, {note}\n",
        std::env::consts::ARCH,
        std::thread::available_parallelism()?,
        features()
    )?;
    writeln!(
        doc,
        "Forced scalar child kernel: {scalar_kernel}. SIMD speed-up is batch scalar kernel / batch SIMD kernel.\n"
    )?;
    doc.push_str("| set | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |\n| --- | --- | ---: | ---: | ---: | ---: | ---: |\n");
    let mut slower = Vec::new();
    for ((row, scalar), simd) in rows.iter().zip(scalar).zip(simd) {
        writeln!(
            doc,
            "| {} | {} | {} | {:.6} | {scalar:.6} | {simd:.6} | {:.4}x |",
            row.set,
            row.ty,
            row.lanes,
            row.time,
            scalar / simd
        )?;
        if simd > scalar {
            slower.push(format!("{} {} ({} lanes)", row.set, row.ty, row.lanes));
        }
    }
    if !slower.is_empty() {
        writeln!(
            doc,
            "\nThe SIMD kernel is slower than the scalar kernel for: {}.",
            slower.join(", ")
        )?;
    }
    doc.push_str("\nNumbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.\n");
    Ok(doc)
}

fn main() -> Fallible<()> {
    let (mut quick, mut is_child, mut path, mut note) = (false, false, None, String::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => quick = true,
            "--child" => is_child = true,
            "--write" => path = Some(args.next().ok_or("--write needs a path")?),
            "--note" => note = args.next().ok_or("--note needs text")?,
            // Cargo can pass this flag to harness-free benchmarks.
            "--bench" => {}
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let mut stdout = io::stdout().lock();
    if is_child {
        writeln!(stdout, "{}", batch_kernel())?;
        for row in suite(quick, true)? {
            writeln!(stdout, "{:.9}", row.time)?;
        }
    } else {
        let doc = document(quick, &note)?;
        if let Some(path) = path {
            std::fs::write(path, &doc)?;
        }
        writeln!(stdout, "{doc}")?;
    }
    Ok(())
}
