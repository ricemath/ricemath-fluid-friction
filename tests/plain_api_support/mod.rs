//! Source-derived signatures and plain scalar compatibility samples.
use ricemath_fluid_friction::{self as api, Error, Float, Method, duct_laminar as duct};
use std::{collections::BTreeMap, fs, path::Path};

pub(crate) type Rows = BTreeMap<String, String>;

// Ignore documentation and line comments before looking for declarations.
fn declarations(text: &str, prefix: &str, ending: char, rows: &mut Rows, path: &str) {
    let source = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    for tail in source.split(prefix).skip(1) {
        if let Some((signature, _)) = tail.split_once(ending) {
            let signature = signature.split_whitespace().collect::<Vec<_>>().join(" ");
            let name = signature
                .split(['<', '('])
                .next()
                .unwrap_or_default()
                .trim();
            if name.starts_with('$') {
                continue;
            }
            rows.insert(
                format!("rust:{path}::{name}"),
                format!("{prefix}{signature}"),
            );
        }
    }
}

pub(crate) fn signatures(root: &Path) -> Result<Rows, Box<dyn core::error::Error>> {
    let mut rows = Rows::new();
    // Follow the public modules declared by the crate, including new modules.
    let lib = fs::read_to_string(root.join("src/lib.rs"))?;
    declarations(&lib, "pub fn ", '{', &mut rows, "root");
    for line in lib.lines().filter_map(|line| line.strip_prefix("pub mod ")) {
        let module = line.trim_end_matches(';');
        let text = fs::read_to_string(root.join(format!("src/{module}.rs")))?;
        declarations(&text, "pub fn ", '{', &mut rows, module);
        declarations(&text, "pub const fn ", '{', &mut rows, module);
    }
    let float = fs::read_to_string(root.join("src/float.rs"))?;
    let trait_body = float
        .split_once("pub trait Float:")
        .ok_or("missing Float")?
        .1
        .split_once("impl Float")
        .ok_or("missing Float implementation")?
        .0;
    declarations(trait_body, "fn ", ';', &mut rows, "Float");
    let header = fs::read_to_string(root.join("capi/include/ricemath_fluid_friction.h"))?;
    for line in header
        .lines()
        .filter(|line| line.contains("rm_friction_") && line.trim_end().ends_with(';'))
    {
        let (_, tail) = line.split_once("rm_friction_").ok_or("C function name")?;
        let name = tail.split('(').next().ok_or("C parameters")?;
        // Number forms add entry points without changing the pinned plain API.
        if let Some(base) = name
            .strip_suffix("_ratio")
            .or_else(|| name.strip_suffix("_i64"))
        {
            if header.contains(&format!("rm_friction_{base}(")) {
                continue;
            }
        }
        rows.insert(
            format!("c:rm_friction_{name}"),
            line.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    }
    Ok(rows)
}

fn samples<T: Float>() -> Result<Vec<(String, T)>, Error> {
    let mut rows = Vec::new();
    for (point, (re, ed)) in [(1e4, 1e-5), (1e5, 1e-4), (1e6, 1e-3)]
        .into_iter()
        .enumerate()
    {
        let (re, ed) = (T::from_f64(re), T::from_f64(ed));
        macro_rules! sample {
            ($name:ident, $($arg:expr),+) => {
                rows.push((format!("{}:{point}", stringify!($name)), api::$name($($arg),+)?));
            };
        }
        sample!(laminar, re);
        sample!(blasius, re);
        sample!(prandtl_von_karman_nikuradse, re);
        sample!(von_karman, ed);
        macro_rules! pairs {
            ($($name:ident),+) => { $(sample!($name, re, ed);)+ };
        }
        pairs!(
            colebrook,
            clamond,
            moody,
            alshul_1952,
            wood_1966,
            churchill_1973,
            eck_1973,
            jain_1976,
            swamee_jain_1976,
            churchill_1977,
            chen_1979,
            round_1980,
            shacham_1980,
            barr_1981,
            zigrang_sylvester_1,
            zigrang_sylvester_2,
            haaland,
            serghides_1,
            serghides_2,
            tsal_1989,
            manadilli_1997,
            romeo_2002,
            sonnad_goudar_2006,
            rao_kumar_2007,
            buzzelli_2008,
            avci_karagoz_2009,
            papaevangelo_2010,
            brkic_2011_1,
            brkic_2011_2,
            fang_2011,
            friction_factor
        );
        for method in Method::ALL {
            rows.push((
                format!("friction_factor_with:{}:{point}", method.name()),
                api::friction_factor_with(method, re, ed)?,
            ));
        }
        let scale = T::from_f64(f64::from(u32::try_from(point).unwrap_or_default()) + 1.0);
        sample!(
            darcy_weisbach,
            T::from_f64(0.02),
            scale,
            T::from_f64(0.1),
            T::from_f64(1000.0),
            scale
        );
        sample!(
            one_phase_dp,
            scale,
            T::from_f64(1000.0),
            T::from_f64(0.001),
            T::from_f64(0.1),
            T::from_f64(1e-5),
            scale
        );
        rows.extend(duct_samples(point, scale)?);
    }
    Ok(rows)
}

pub(crate) fn snapshot(root: &Path) -> Result<Rows, Box<dyn core::error::Error>> {
    let mut rows = signatures(root)?;
    let lib = fs::read_to_string(root.join("src/lib.rs"))?;
    for export in lib.split("\npub use ").skip(1) {
        let (export, _) = export.split_once(';').ok_or("unfinished export")?;
        let (module, names) = export.split_once("::").ok_or("export path")?;
        for name in names
            .trim_matches(['{', '}'])
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            rows.insert(format!("export:{name}"), module.to_owned());
        }
    }
    for (key, value) in samples::<f64>()? {
        rows.insert(
            format!("bits:f64:{key}"),
            format!("{:016x}", value.to_bits()),
        );
    }
    for (key, value) in samples::<f32>()? {
        rows.insert(
            format!("bits:f32:{key}"),
            format!("{:08x}", value.to_bits()),
        );
    }
    Ok(rows)
}

fn duct_samples<T: Float>(point: usize, scale: T) -> Result<Vec<(String, T)>, Error> {
    let mut rows = Vec::new();
    let ratio = scale / T::from_f64(4.0);
    rows.push((
        format!("rectangular_laminar_product:{point}"),
        duct::rectangular_laminar_product(ratio)?,
    ));
    rows.push((
        format!("annular_laminar_product:{point}"),
        duct::annular_laminar_product(ratio)?,
    ));
    rows.push((
        format!("rectangular_hydraulic_diameter:{point}"),
        duct::rectangular_hydraulic_diameter(scale, T::from_f64(4.0))?,
    ));
    rows.push((
        format!("annular_hydraulic_diameter:{point}"),
        duct::annular_hydraulic_diameter(scale, T::from_f64(4.0))?,
    ));
    Ok(rows)
}
