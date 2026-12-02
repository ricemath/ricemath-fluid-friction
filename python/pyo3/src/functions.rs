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
    Laminar = 0 => "LAMINAR"; Colebrook = 1 => "COLEBROOK"; Clamond = 2 => "CLAMOND"; Blasius = 3 => "BLASIUS"; PrandtlVonKarmanNikuradse = 4 => "PRANDTL_VON_KARMAN_NIKURADSE"; VonKarman = 5 => "VON_KARMAN"; Moody = 6 => "MOODY"; Alshul1952 = 7 => "ALSHUL_1952"; Wood1966 = 8 => "WOOD_1966"; Churchill1973 = 9 => "CHURCHILL_1973"; Eck1973 = 10 => "ECK_1973"; Jain1976 = 11 => "JAIN_1976"; SwameeJain1976 = 12 => "SWAMEE_JAIN_1976"; Churchill1977 = 13 => "CHURCHILL_1977"; Chen1979 = 14 => "CHEN_1979"; Round1980 = 15 => "ROUND_1980"; Shacham1980 = 16 => "SHACHAM_1980"; Barr1981 = 17 => "BARR_1981"; ZigrangSylvester1 = 18 => "ZIGRANG_SYLVESTER_1"; ZigrangSylvester2 = 19 => "ZIGRANG_SYLVESTER_2"; Haaland = 20 => "HAALAND"; Serghides1 = 21 => "SERGHIDES_1"; Serghides2 = 22 => "SERGHIDES_2"; Tsal1989 = 23 => "TSAL_1989"; Manadilli1997 = 24 => "MANADILLI_1997"; Romeo2002 = 25 => "ROMEO_2002"; SonnadGoudar2006 = 26 => "SONNAD_GOUDAR_2006"; RaoKumar2007 = 27 => "RAO_KUMAR_2007"; Buzzelli2008 = 28 => "BUZZELLI_2008"; AvciKaragoz2009 = 29 => "AVCI_KARAGOZ_2009"; Papaevangelo2010 = 30 => "PAPAEVANGELO_2010"; Brkic20111 = 31 => "BRKIC_2011_1"; Brkic20112 = 32 => "BRKIC_2011_2"; Fang2011 = 33 => "FANG_2011";
);
pub(crate) fn method(value: &Bound<'_, PyAny>) -> PyResult<core_api::Method> {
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
    ($module:ident; $($(#[$attr:meta])* $name:ident($($arg:ident),+));+ $(;)?) => {
        pub(crate) mod $module {
            use super::*;
            $(
                $(#[$attr])*
                #[pyfunction]
                pub(super) fn $name($($arg: $module),+) -> PyResult<f64> {
                    core_api::$name($($arg),+).map(f64::from).map_err(|e| errors::map(e, &[$(stringify!($arg)),+]))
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
macro_rules! all_scalars {
    ($ty:ident) => {
        scalar!($ty; laminar(re); blasius(re); prandtl_von_karman_nikuradse(re);
            von_karman(ed); colebrook(re, ed); clamond(re, ed); friction_factor(re, ed);
            #[doc = "Moody's Darcy friction factor:\n`fd = 0.0055 * (1 + (20000 * ed + 1000000 / re)^(1/3))`.\nThis is four times the Fanning factor in the spec."]
            moody(re, ed);
            #[doc = "Alshul's Darcy friction factor: `fd = 0.11 * (68 / re + ed)^0.25`."]
            alshul_1952(re, ed);
            #[doc = "Wood's Darcy friction factor:\n`fd = 0.094 * ed^0.225 + 0.53 * ed + 88 * ed^0.4 * re^(-a)`,\nwhere `a = 1.62 * ed^0.134`."]
            wood_1966(re, ed);
            #[doc = "Churchill's 1973 Darcy friction factor:\n`1 / sqrt(fd) = -2 * log10(ed / 3.7 + (7 / re)^0.9)`."]
            churchill_1973(re, ed);
            #[doc = "Eck's Darcy friction factor:\n`1 / sqrt(fd) = -2 * log10(ed / 3.715 + 15 / re)`."]
            eck_1973(re, ed);
            #[doc = "Jain (1976) Darcy friction factor."]
            jain_1976(re, ed);
            #[doc = "Swamee-Jain (1976) Darcy friction factor."]
            swamee_jain_1976(re, ed);
            #[doc = "Churchill (1977) Darcy friction factor across flow regimes."]
            churchill_1977(re, ed);
            #[doc = "Chen (1979) Darcy friction factor."]
            chen_1979(re, ed);
            #[doc = "Round (1980) Darcy friction factor."]
            round_1980(re, ed);
            #[doc = "Darcy friction factor from Shacham (1980)."]
            shacham_1980(re, ed);
            #[doc = "Darcy friction factor from Barr (1981)."]
            barr_1981(re, ed);
            #[doc = "Darcy friction factor from the first Zigrang–Sylvester (1982) approximation."]
            zigrang_sylvester_1(re, ed);
            #[doc = "Darcy friction factor from the second Zigrang–Sylvester (1982) approximation."]
            zigrang_sylvester_2(re, ed);
            #[doc = "Darcy friction factor from Haaland (1983)."]
            haaland(re, ed);
            #[doc = "Serghides' first correlation: `f = [A - (B-A)^2/(C-2B+A)]^-2`, where\n`A = -2 log10(ed/3.7 + 12/re)`, `B = -2 log10(ed/3.7 + 2.51 A/re)`,\nand `C = -2 log10(ed/3.7 + 2.51 B/re)`."]
            serghides_1(re, ed);
            #[doc = "Serghides' second correlation: `f = [4.781 - (A-4.781)^2/(B-2A+4.781)]^-2`,\nwhere `A = -2 log10(ed/3.7 + 12/re)` and\n`B = -2 log10(ed/3.7 + 2.51 A/re)`."]
            serghides_2(re, ed);
            #[doc = "Tsal's correlation: `A = 0.11 (68/re + ed)^0.25`; `f = A` for `A >= 0.018`,\notherwise `f = 0.0028 + 0.85 A`."]
            tsal_1989(re, ed);
            #[doc = "Manadilli's correlation: `1/sqrt(f) = -2 log10(ed/3.7 + 95/re^0.983 - 96.82/re)`."]
            manadilli_1997(re, ed);
            #[doc = "Romeo's correlation: `I = (ed/7.7918)^0.9924 + (5.3326/(208.815+re))^0.9345`,\n`M = ed/3.827 - (4.567/re) log10(I)`, and\n`1/sqrt(f) = -2 log10(ed/3.7065 - (5.0272/re) log10(M))`."]
            romeo_2002(re, ed);
            #[doc = "Sonnad–Goudar (2006) Darcy friction factor."]
            sonnad_goudar_2006(re, ed);
            #[doc = "Rao–Kumar (2007) Darcy friction factor."]
            rao_kumar_2007(re, ed);
            #[doc = "Buzzelli (2008) Darcy friction factor."]
            buzzelli_2008(re, ed);
            #[doc = "Avci–Karagoz (2009) Darcy friction factor."]
            avci_karagoz_2009(re, ed);
            #[doc = "Calculates the Darcy friction factor with Papaevangelo (2010)."]
            papaevangelo_2010(re, ed);
            #[doc = "Calculates the Darcy friction factor with the first Brkic (2011) formula."]
            brkic_2011_1(re, ed);
            #[doc = "Calculates the Darcy friction factor with the second Brkic (2011) formula."]
            brkic_2011_2(re, ed);
            #[doc = "Calculates the Darcy friction factor with Fang (2011)."]
            fang_2011(re, ed);
            /// The formula is `fd * l / d * rho * v * v / 2`.
            darcy_weisbach(fd, l, d, rho, v);
            /// Pressure drop from mass flow and fluid properties using Darcy-Weisbach.
            one_phase_dp(m, rho, mu, d, roughness, l));
    };
}
all_scalars!(f64);
all_scalars!(f32);
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Method>()?;
    m.add("LAMINAR_TRANSITION_PIPE", core_api::LAMINAR_TRANSITION_PIPE)?;
    m.add("VERSION", core_api::VERSION)?;
    f64::register(m, "")?;
    f32::register(m, "_f32")
}
