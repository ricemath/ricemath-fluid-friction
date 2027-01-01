//! Emit native core results for the Node WebAssembly equal-bits replay.
use ricemath_fluid_friction::{self as core, Error, Float, Method};
use ricemath_fluid_friction_capi::{
    RM_FRICTION_INVALID_INPUT, RM_FRICTION_NO_VALUE, RM_FRICTION_OK,
};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
};

#[path = "../../tests/sverif/support.rs"]
mod fresh_support;

type Fallible<T> = Result<T, Box<dyn ::core::error::Error>>;

fn core<T: Float>(name: &str, re: T, ed: T) -> Fallible<Result<T, Error>> {
    macro_rules! pairs {
        ($($f:ident;)*) => { Ok(match name {
            $(stringify!($f) => core::$f(re, ed),)*
            "laminar" => core::laminar(re),
            "blasius" => core::blasius(re),
            "prandtl_von_karman_nikuradse" => core::prandtl_von_karman_nikuradse(re),
            "von_karman" => core::von_karman(ed),
            _ => return Err(format!("unknown function: {name}").into()),
        }) };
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

trait Bits: Float {
    const PRECISION: &'static str;
    fn hex(self) -> String;
}
impl Bits for f64 {
    const PRECISION: &'static str = "f64";
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    const PRECISION: &'static str = "f32";
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}
fn parameters(name: &str) -> &'static [&'static str] {
    match name {
        "laminar" | "blasius" | "prandtl_von_karman_nikuradse" => &["re"],
        "von_karman" => &["ed"],
        _ => &["re", "ed"],
    }
}
fn emit<T: Bits>(
    kind: &str,
    inputs: &str,
    result: Result<T, Error>,
    names: &[&str],
) -> Fallible<()> {
    let details = match result {
        Err(error @ Error::InvalidInput { name, reason }) => {
            format!("{name}\t{reason}\t{error}")
        }
        Err(error @ Error::NoValue { reason }) => format!("-\t{reason}\t{error}"),
        _ => "-\t-\t-".to_owned(),
    };
    let (status, value) = match result {
        Ok(value) => (RM_FRICTION_OK, value.hex()),
        Err(error) => {
            let status = match error {
                Error::InvalidInput { name, .. } => {
                    RM_FRICTION_INVALID_INPUT
                        + match names.iter().position(|n| *n == name) {
                            Some(k) => 256 * (i32::try_from(k)? + 1),
                            None => 0,
                        }
                }
                Error::NoValue { .. } => RM_FRICTION_NO_VALUE,
                _ => return Err(format!("unknown core error: {error}").into()),
            };
            (status, "-".to_owned())
        }
    };
    if std::env::args().any(|arg| arg == "--details") {
        writeln!(
            io::stdout().lock(),
            "R\t{kind}\t{}\t{inputs}\t{status}\t{value}\t{details}",
            T::PRECISION
        )?;
    } else {
        writeln!(
            io::stdout().lock(),
            "{kind}\t{}\t{inputs}\t{status}\t{value}",
            T::PRECISION
        )?;
    }
    Ok(())
}
fn direct<T: Bits>(name: &str, re: T, ed: T) -> Fallible<()> {
    let names = parameters(name);
    let r = if names.contains(&"re") {
        re.hex()
    } else {
        "-".into()
    };
    let e = if names.contains(&"ed") {
        ed.hex()
    } else {
        "-".into()
    };
    emit(
        "F",
        &format!("{name}\t{r}\t{e}"),
        core(name, re, ed)?,
        names,
    )
}
fn rows(file: &str, columns: &str, count: usize) -> Fallible<Vec<Vec<String>>> {
    let text = fs::read_to_string(format!(
        "{}/{file}",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures")
    ))?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some(columns), "{file}: columns");
    let rows: Vec<Vec<String>> = lines
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(rows.len(), count, "{file}: row count");
    Ok(rows)
}
fn num<T: Float>(s: &str, default: f64) -> Fallible<T> {
    Ok(T::from_f64(if s == "-" { default } else { s.parse()? }))
}
fn replay<T: Bits>(friction: &str, pressure: &str, count: usize) -> Fallible<usize> {
    let mut calls = 0;
    let mut seen = BTreeSet::new();
    for f in rows(
        friction,
        "function\tre\ted\tin_range\to\to_dec\tx\tk\tband\tmono",
        count,
    )? {
        let [name, re_field, ed_field, ..] = f.as_slice() else {
            return Err("friction fixture requires at least three fields".into());
        };
        let name = name.as_str();
        seen.insert(name.to_owned());
        let re = num::<T>(re_field, 1e5)?;
        let ed = num::<T>(ed_field, 0.0)?;
        direct(name, re, ed)?;
        calls += 1;
        if name != "friction_factor" {
            let method = *Method::ALL
                .iter()
                .find(|m| m.name() == name)
                .ok_or("unknown method name")?;
            emit(
                "W",
                &format!("{name}\t{}\t{}", re.hex(), ed.hex()),
                core::friction_factor_with(method, re, ed),
                &["method", "re", "ed"],
            )?;
            calls += 1;
        }
    }
    let names: BTreeSet<_> = Method::ALL
        .iter()
        .map(|m| m.name().to_owned())
        .chain(["friction_factor".to_owned()])
        .collect();
    assert_eq!(seen, names, "all 35 functions must have fixtures");
    for name in names {
        for &parameter in parameters(&name) {
            let invalid: &[f64] = if parameter == "re" {
                &[0.0, -1.0, f64::NAN, f64::INFINITY]
            } else {
                &[-1e-3, f64::NAN, f64::INFINITY]
            };
            for &bad in invalid {
                let re = T::from_f64(if parameter == "re" { bad } else { 1e5 });
                let ed = T::from_f64(if parameter == "ed" { bad } else { 1e-4 });
                direct(&name, re, ed)?;
                calls += 1;
            }
        }
    }
    calls += replay_pressure::<T>(pressure)?;
    Ok(calls)
}
fn replay_pressure<T: Bits>(pressure: &str) -> Fallible<usize> {
    let mut calls = 0;
    for f in rows(
        pressure,
        "m\trho\tmu\td\troughness\tl\tv\tre\tfd\tdp\tdp_dec\tx\tk",
        129,
    )? {
        let p: Vec<T> = f.iter().map(|s| num(s, 0.0)).collect::<Fallible<_>>()?;
        let [m, rho, mu, d, roughness, l, v, _re, fd, ..] = p.as_slice() else {
            return Err("pressure fixture requires at least nine fields".into());
        };
        let inputs = [*m, *rho, *mu, *d, *roughness, *l]
            .iter()
            .map(|v| v.hex())
            .collect::<Vec<_>>()
            .join("\t");
        emit(
            "P",
            &inputs,
            core::one_phase_dp(*m, *rho, *mu, *d, *roughness, *l),
            &["m", "rho", "mu", "d", "roughness", "l"],
        )?;
        let inputs = [*fd, *l, *d, *rho, *v]
            .iter()
            .map(|v| v.hex())
            .collect::<Vec<_>>()
            .join("\t");
        emit(
            "Q",
            &inputs,
            core::darcy_weisbach(*fd, *l, *d, *rho, *v),
            &["fd", "l", "d", "rho", "v"],
        )?;
        calls += 2;
    }
    Ok(calls)
}
// Python opts in so existing consumers retain their replay protocol and call count.
fn replay_ducts<T: Bits>() -> Fallible<usize> {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/data/duct_laminar.tsv"
    ))?;
    let mut calls = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, first, second, _, _] = fields.as_slice() else {
            return Err("duct fixture requires five fields".into());
        };
        duct::<T>(name, num(first, 0.0)?, num(second, 0.0)?)?;
        calls += 1;
    }
    for (name, names) in [
        ("rectangular_laminar_product", &["aspect_ratio"][..]),
        ("annular_laminar_product", &["radius_ratio"][..]),
        ("rectangular_hydraulic_diameter", &["width", "height"][..]),
        (
            "annular_hydraulic_diameter",
            &["inner_radius", "outer_radius"][..],
        ),
    ] {
        for position in 0..names.len() {
            for bad in [-1.0, f64::NAN, f64::INFINITY] {
                let first = T::from_f64(if position == 0 { bad } else { 0.5 });
                let second = T::from_f64(if position == 1 { bad } else { 1.0 });
                duct::<T>(name, first, second)?;
                calls += 1;
            }
        }
    }
    Ok(calls)
}
fn duct<T: Bits>(name: &str, a: T, b: T) -> Fallible<()> {
    use core::duct_laminar as ducts;
    let (result, names): (_, &[&str]) = match name {
        "rectangular_laminar_product" => (ducts::rectangular_laminar_product(a), &["aspect_ratio"]),
        "annular_laminar_product" => (ducts::annular_laminar_product(a), &["radius_ratio"]),
        "rectangular_hydraulic_diameter" => (
            ducts::rectangular_hydraulic_diameter(a, b),
            &["width", "height"],
        ),
        "annular_hydraulic_diameter" => (
            ducts::annular_hydraulic_diameter(a, b),
            &["inner_radius", "outer_radius"],
        ),
        _ => return Err(format!("unknown duct function: {name}").into()),
    };
    let second = if names.len() == 1 {
        "-".to_owned()
    } else {
        b.hex()
    };
    emit(
        "F",
        &format!("{name}\t{}\t{second}", a.hex()),
        result,
        names,
    )
}
fn fresh_points<T: Bits>(ducts: bool) -> Fallible<usize> {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/sverif/generated/fresh_points.tsv"
    ))?;
    let mut count = 0;
    for line in text.lines().skip(2).filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let [name, precision, first, second, _, _] = f.as_slice() else {
            return Err("fresh record requires six fields".into());
        };
        let name = *name;
        if *precision != T::PRECISION {
            continue;
        }
        if name
            .split('@')
            .next()
            .ok_or("missing family")?
            .ends_with("_u")
        {
            if !ducts || !std::env::args().any(|a| a == "--uncertain") {
                continue;
            }
            let x = fresh_support::numbers::<T>(first)?;
            let sd = fresh_support::numbers::<T>(second)?;
            let (v, u, g) = fresh_support::uncertain(name, &x, &sd)?;
            let encode = |xs: &[T]| xs.iter().map(|x| x.hex()).collect::<Vec<_>>().join(",");
            writeln!(
                io::stdout().lock(),
                "U\t{}\t{name}\t{}\t{}\t{}\t{}\t{}",
                T::PRECISION,
                encode(&x),
                encode(&sd),
                v.hex(),
                u.hex(),
                encode(&g)
            )?;
        } else if name.starts_with("rectangular_") || name.starts_with("annular_") {
            if !ducts {
                continue;
            }
            let x = fresh_support::numbers::<T>(first)?;
            duct(
                name,
                *x.first().ok_or("missing duct input")?,
                *x.get(1).unwrap_or(&T::from_f64(0.0)),
            )?;
        } else if name == "one_phase_dp" || name == "darcy_weisbach" {
            let x = fresh_support::numbers::<T>(first)?;
            let inputs = x.iter().map(|x| x.hex()).collect::<Vec<_>>().join("\t");
            let (kind, names): (_, &[&str]) = if name == "one_phase_dp" {
                ("P", &["m", "rho", "mu", "d", "roughness", "l"])
            } else {
                ("Q", &["fd", "l", "d", "rho", "v"])
            };
            emit(kind, &inputs, fresh_support::scalar(name, &x), names)?;
        } else {
            let re = num::<T>(first, 1e5)?;
            let ed = num::<T>(second, 0.0)?;
            if name == "friction_factor_with" {
                emit(
                    "W",
                    &format!("clamond\t{}\t{}", re.hex(), ed.hex()),
                    core::friction_factor_with(Method::Clamond, re, ed),
                    &["method", "re", "ed"],
                )?;
            } else {
                direct(name, re, ed)?;
            }
        }
        count += 1;
    }
    assert!(count >= 226);
    Ok(count)
}
fn main() -> Fallible<()> {
    let mut count = replay::<f64>("friction.tsv", "pressure.tsv", 4472)?
        + replay::<f32>("friction_f32.tsv", "pressure_f32.tsv", 4470)?;
    if std::env::args().any(|arg| arg == "--ducts") {
        count += replay_ducts::<f64>()? + replay_ducts::<f32>()?;
    }
    let ducts = std::env::args().any(|arg| arg == "--ducts");
    count += fresh_points::<f64>(ducts)? + fresh_points::<f32>(ducts)?;
    writeln!(io::stdout().lock(), "END\t{count}")?;
    Ok(())
}
