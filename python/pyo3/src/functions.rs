//! Scalar bindings with the native arithmetic precision.
use crate::errors;
use pyo3::prelude::*;
use ricemath_fluid_friction as core_api;

/// Stable method identifiers shared with the C API.
#[pyclass(eq, eq_int)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Method {
    LAMINAR = 0,
    COLEBROOK = 1,
    CLAMOND = 2,
    BLASIUS = 3,
    PRANDTL_VON_KARMAN_NIKURADSE = 4,
    VON_KARMAN = 5,
    MOODY = 6,
    ALSHUL_1952 = 7,
    WOOD_1966 = 8,
    CHURCHILL_1973 = 9,
    ECK_1973 = 10,
    JAIN_1976 = 11,
    SWAMEE_JAIN_1976 = 12,
    CHURCHILL_1977 = 13,
    CHEN_1979 = 14,
    ROUND_1980 = 15,
    SHACHAM_1980 = 16,
    BARR_1981 = 17,
    ZIGRANG_SYLVESTER_1 = 18,
    ZIGRANG_SYLVESTER_2 = 19,
    HAALAND = 20,
    SERGHIDES_1 = 21,
    SERGHIDES_2 = 22,
    TSAL_1989 = 23,
    MANADILLI_1997 = 24,
    ROMEO_2002 = 25,
    SONNAD_GOUDAR_2006 = 26,
    RAO_KUMAR_2007 = 27,
    BUZZELLI_2008 = 28,
    AVCI_KARAGOZ_2009 = 29,
    PAPAEVANGELO_2010 = 30,
    BRKIC_2011_1 = 31,
    BRKIC_2011_2 = 32,
    FANG_2011 = 33,
}

fn method(value: &Bound<'_, PyAny>) -> PyResult<core_api::Method> {
    let index = if let Ok(member) = value.extract::<PyRef<'_, Method>>() {
        usize::try_from(*member as i32).ok()
    } else {
        value.extract::<usize>().ok()
    };
    index
        .and_then(|i| core_api::Method::ALL.get(i).copied())
        .ok_or_else(errors::unknown)
}

macro_rules! scalar {
    ($module:ident; $($name:ident($($arg:ident),+));+ $(;)?) => {
        pub(crate) mod $module {
            use super::*;
            $(
                #[pyfunction]
                pub(super) fn $name($($arg: $module),+) -> PyResult<f64> {
                    core_api::$name($($arg),+).map(f64::from)
                        .map_err(|e| errors::map(e, &[$(stringify!($arg)),+]))
                }
            )+
            #[pyfunction]
            pub(super) fn friction_factor_with(
                method: &Bound<'_, PyAny>, re: $module, ed: $module,
            ) -> PyResult<f64> {
                core_api::friction_factor_with(super::method(method)?, re, ed)
                    .map(f64::from).map_err(|e| errors::map(e, &["method", "re", "ed"]))
            }
            pub(super) fn register(m: &Bound<'_, PyModule>, suffix: &str) -> PyResult<()> {
                $(m.add(concat!(stringify!($name)).to_owned() + suffix,
                    wrap_pyfunction!($name, m)?)?;)+
                m.add("friction_factor_with".to_owned() + suffix,
                    wrap_pyfunction!(friction_factor_with, m)?)?;
                Ok(())
            }
        }
    };
}
scalar!(f64; laminar(re); blasius(re); prandtl_von_karman_nikuradse(re);
    von_karman(ed); colebrook(re, ed); clamond(re, ed); friction_factor(re, ed));
scalar!(f32; laminar(re); blasius(re); prandtl_von_karman_nikuradse(re);
    von_karman(ed); colebrook(re, ed); clamond(re, ed); friction_factor(re, ed));

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Method>()?;
    m.add("LAMINAR_TRANSITION_PIPE", core_api::LAMINAR_TRANSITION_PIPE)?;
    m.add("VERSION", core_api::VERSION)?;
    f64::register(m, "")?;
    f32::register(m, "_f32")
}
