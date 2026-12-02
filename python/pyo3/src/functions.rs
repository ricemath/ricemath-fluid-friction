//! Scalar bindings with the native arithmetic precision.
use crate::errors;
use pyo3::prelude::*;
use ricemath_fluid_friction as core_api;

macro_rules! methods {
    ($($variant:ident = $number:literal => $name:literal);+ $(;)?) => {
        #[pyclass(eq, eq_int)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub(crate) enum Method {
            $(#[pyo3(name = $name)] $variant = $number,)+
        }
    };
}
methods!(
    Laminar = 0 => "LAMINAR"; Colebrook = 1 => "COLEBROOK"; Clamond = 2 => "CLAMOND";
    Blasius = 3 => "BLASIUS"; PrandtlVonKarmanNikuradse = 4 => "PRANDTL_VON_KARMAN_NIKURADSE"; VonKarman = 5 => "VON_KARMAN";
    Moody = 6 => "MOODY"; Alshul1952 = 7 => "ALSHUL_1952"; Wood1966 = 8 => "WOOD_1966";
    Churchill1973 = 9 => "CHURCHILL_1973"; Eck1973 = 10 => "ECK_1973"; Jain1976 = 11 => "JAIN_1976";
    SwameeJain1976 = 12 => "SWAMEE_JAIN_1976"; Churchill1977 = 13 => "CHURCHILL_1977"; Chen1979 = 14 => "CHEN_1979";
    Round1980 = 15 => "ROUND_1980"; Shacham1980 = 16 => "SHACHAM_1980"; Barr1981 = 17 => "BARR_1981";
    ZigrangSylvester1 = 18 => "ZIGRANG_SYLVESTER_1"; ZigrangSylvester2 = 19 => "ZIGRANG_SYLVESTER_2"; Haaland = 20 => "HAALAND";
    Serghides1 = 21 => "SERGHIDES_1"; Serghides2 = 22 => "SERGHIDES_2"; Tsal1989 = 23 => "TSAL_1989";
    Manadilli1997 = 24 => "MANADILLI_1997"; Romeo2002 = 25 => "ROMEO_2002"; SonnadGoudar2006 = 26 => "SONNAD_GOUDAR_2006";
    RaoKumar2007 = 27 => "RAO_KUMAR_2007"; Buzzelli2008 = 28 => "BUZZELLI_2008"; AvciKaragoz2009 = 29 => "AVCI_KARAGOZ_2009";
    Papaevangelo2010 = 30 => "PAPAEVANGELO_2010"; Brkic20111 = 31 => "BRKIC_2011_1"; Brkic20112 = 32 => "BRKIC_2011_2";
    Fang2011 = 33 => "FANG_2011";
);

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
