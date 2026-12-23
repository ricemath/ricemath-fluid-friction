//! The Darcy friction factor with automatic or explicit method selection.
//!
//! Both entry points validate both inputs and use laminar flow below Reynolds number 2040.
//! Source: fluids (MIT), `fluids/friction.py`, `friction_factor` and
//! `LAMINAR_TRANSITION_PIPE`; see the dispatcher specs for provenance and validation.

use crate::input::{check_ed, check_re};
use crate::{Error, Float};

/// Reynolds number below which every dispatcher method uses laminar flow.
pub const LAMINAR_TRANSITION_PIPE: f64 = 2040.0;

/// A friction-factor method, applied at or above [`LAMINAR_TRANSITION_PIPE`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Method {
    /// Selects [`laminar`](crate::laminar::laminar).
    Laminar,
    /// Selects [`colebrook`](crate::colebrook::colebrook).
    Colebrook,
    /// Selects [`clamond`](crate::limits::clamond).
    Clamond,
    /// Selects [`blasius`](crate::limits::blasius).
    Blasius,
    /// Selects [`prandtl_von_karman_nikuradse`](crate::limits::prandtl_von_karman_nikuradse).
    PrandtlVonKarmanNikuradse,
    /// Selects [`von_karman`](crate::limits::von_karman).
    VonKarman,
    /// Selects [`moody`](crate::explicit_1947_1973::moody).
    Moody,
    /// Selects [`alshul_1952`](crate::explicit_1947_1973::alshul_1952).
    Alshul1952,
    /// Selects [`wood_1966`](crate::explicit_1947_1973::wood_1966).
    Wood1966,
    /// Selects [`churchill_1973`](crate::explicit_1947_1973::churchill_1973).
    Churchill1973,
    /// Selects [`eck_1973`](crate::explicit_1947_1973::eck_1973).
    Eck1973,
    /// Selects [`jain_1976`](crate::explicit_1976_1980::jain_1976).
    Jain1976,
    /// Selects [`swamee_jain_1976`](crate::explicit_1976_1980::swamee_jain_1976).
    SwameeJain1976,
    /// Selects [`churchill_1977`](crate::explicit_1976_1980::churchill_1977).
    Churchill1977,
    /// Selects [`chen_1979`](crate::explicit_1976_1980::chen_1979).
    Chen1979,
    /// Selects [`round_1980`](crate::explicit_1976_1980::round_1980).
    Round1980,
    /// Selects [`shacham_1980`](crate::explicit_1980_1983::shacham_1980).
    Shacham1980,
    /// Selects [`barr_1981`](crate::explicit_1980_1983::barr_1981).
    Barr1981,
    /// Selects [`zigrang_sylvester_1`](crate::explicit_1980_1983::zigrang_sylvester_1).
    ZigrangSylvester1,
    /// Selects [`zigrang_sylvester_2`](crate::explicit_1980_1983::zigrang_sylvester_2).
    ZigrangSylvester2,
    /// Selects [`haaland`](crate::explicit_1980_1983::haaland).
    Haaland,
    /// Selects [`serghides_1`](crate::explicit_1984_2002::serghides_1).
    Serghides1,
    /// Selects [`serghides_2`](crate::explicit_1984_2002::serghides_2).
    Serghides2,
    /// Selects [`tsal_1989`](crate::explicit_1984_2002::tsal_1989).
    Tsal1989,
    /// Selects [`manadilli_1997`](crate::explicit_1984_2002::manadilli_1997).
    Manadilli1997,
    /// Selects [`romeo_2002`](crate::explicit_1984_2002::romeo_2002).
    Romeo2002,
    /// Selects [`sonnad_goudar_2006`](crate::explicit_2006_2009::sonnad_goudar_2006).
    SonnadGoudar2006,
    /// Selects [`rao_kumar_2007`](crate::explicit_2006_2009::rao_kumar_2007).
    RaoKumar2007,
    /// Selects [`buzzelli_2008`](crate::explicit_2006_2009::buzzelli_2008).
    Buzzelli2008,
    /// Selects [`avci_karagoz_2009`](crate::explicit_2006_2009::avci_karagoz_2009).
    AvciKaragoz2009,
    /// Selects [`papaevangelo_2010`](crate::explicit_2010_2011::papaevangelo_2010).
    Papaevangelo2010,
    /// Selects [`brkic_2011_1`](crate::explicit_2010_2011::brkic_2011_1).
    Brkic2011One,
    /// Selects [`brkic_2011_2`](crate::explicit_2010_2011::brkic_2011_2).
    Brkic2011Two,
    /// Selects [`fang_2011`](crate::explicit_2010_2011::fang_2011).
    Fang2011,
}

impl Method {
    /// Every supported method.
    pub const ALL: [Method; 34] = [
        Self::Laminar,
        Self::Colebrook,
        Self::Clamond,
        Self::Blasius,
        Self::PrandtlVonKarmanNikuradse,
        Self::VonKarman,
        Self::Moody,
        Self::Alshul1952,
        Self::Wood1966,
        Self::Churchill1973,
        Self::Eck1973,
        Self::Jain1976,
        Self::SwameeJain1976,
        Self::Churchill1977,
        Self::Chen1979,
        Self::Round1980,
        Self::Shacham1980,
        Self::Barr1981,
        Self::ZigrangSylvester1,
        Self::ZigrangSylvester2,
        Self::Haaland,
        Self::Serghides1,
        Self::Serghides2,
        Self::Tsal1989,
        Self::Manadilli1997,
        Self::Romeo2002,
        Self::SonnadGoudar2006,
        Self::RaoKumar2007,
        Self::Buzzelli2008,
        Self::AvciKaragoz2009,
        Self::Papaevangelo2010,
        Self::Brkic2011One,
        Self::Brkic2011Two,
        Self::Fang2011,
    ];

    /// This function tells you the short text name of a method, for example for a menu or a report. You call it as `Method::name`.
    ///
    /// The Rust function name, also used in the reference fixtures.
    ///
    /// # Usage
    ///
    /// Use this for a method label; use [`friction_factor_with`] to compute a factor.
    /// The input is a [`Method`] variant, with no units or numeric range.
    /// The label names the selected method even when dispatch uses laminar flow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_friction::Method;
    /// assert_eq!(Method::Colebrook.name(), "colebrook");
    /// ```
    ///
    /// # How it fits
    ///
    /// Pass the same `Method` to [`crate::friction_factor_with()`] to compute the value. [`crate::friction_factor()`] uses the default method, `Clamond`.
    /// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
    ///
    /// # See also
    ///
    /// [`friction_factor_with`] evaluates a selected method.
    /// [`friction_factor`] selects the default method.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Laminar => "laminar",
            Self::Colebrook => "colebrook",
            Self::Clamond => "clamond",
            Self::Blasius => "blasius",
            Self::PrandtlVonKarmanNikuradse => "prandtl_von_karman_nikuradse",
            Self::VonKarman => "von_karman",
            Self::Moody => "moody",
            Self::Alshul1952 => "alshul_1952",
            Self::Wood1966 => "wood_1966",
            Self::Churchill1973 => "churchill_1973",
            Self::Eck1973 => "eck_1973",
            Self::Jain1976 => "jain_1976",
            Self::SwameeJain1976 => "swamee_jain_1976",
            Self::Churchill1977 => "churchill_1977",
            Self::Chen1979 => "chen_1979",
            Self::Round1980 => "round_1980",
            Self::Shacham1980 => "shacham_1980",
            Self::Barr1981 => "barr_1981",
            Self::ZigrangSylvester1 => "zigrang_sylvester_1",
            Self::ZigrangSylvester2 => "zigrang_sylvester_2",
            Self::Haaland => "haaland",
            Self::Serghides1 => "serghides_1",
            Self::Serghides2 => "serghides_2",
            Self::Tsal1989 => "tsal_1989",
            Self::Manadilli1997 => "manadilli_1997",
            Self::Romeo2002 => "romeo_2002",
            Self::SonnadGoudar2006 => "sonnad_goudar_2006",
            Self::RaoKumar2007 => "rao_kumar_2007",
            Self::Buzzelli2008 => "buzzelli_2008",
            Self::AvciKaragoz2009 => "avci_karagoz_2009",
            Self::Papaevangelo2010 => "papaevangelo_2010",
            Self::Brkic2011One => "brkic_2011_1",
            Self::Brkic2011Two => "brkic_2011_2",
            Self::Fang2011 => "fang_2011",
        }
    }
}

/// This function tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
///
/// Returns the Darcy friction factor: laminar below Reynolds number 2040, else Clamond.
///
/// # Usage
///
/// Use this for automatic regime selection; use [`friction_factor_with`] to select a correlation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Below `re = 2040` it uses laminar flow; at and above it uses Clamond.
/// Roughness must be valid even in laminar flow; the switch is not an accuracy guarantee.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the selected formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::friction_factor;
/// assert_eq!(friction_factor(128.0_f64, 0.0), Ok(0.5));
/// ```
///
/// # How it fits
///
/// It is the same as [`crate::friction_factor_with()`] with the method `Clamond`. [`crate::one_phase_dp()`] calls it for you. After it, you can call [`crate::darcy_weisbach()`] to get a pressure drop.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`friction_factor_with`] lets you choose the method.
/// [`crate::batch::friction_factor_batch`] processes slices.
/// [`crate::colebrook()`] evaluates the turbulent equation directly.
pub fn friction_factor<T: Float>(re: T, ed: T) -> Result<T, Error> {
    friction_factor_with(Method::Clamond, re, ed)
}

/// This function tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
///
/// Returns the Darcy friction factor using `method` at or above Reynolds number 2040.
/// Below that boundary every method uses [`crate::laminar::laminar`].
/// Both inputs are checked even when the selected formula uses only one.
///
/// # Usage
///
/// Use this to choose a [`Method`]; use [`friction_factor`] for the default.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Every method uses laminar flow below `re = 2040`; both inputs are always checked.
/// At and above the boundary, use the selected function's empirical range and precision guidance.
/// Call that function directly if you need its formula below the dispatch boundary.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the selected formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{Method, friction_factor_with};
/// assert!(friction_factor_with(Method::Moody, 1e5_f32, 1e-4).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`crate::friction_factor()`] is the same with the default method. [`Method::name`] gives the text name of a method. Each method is also a function of its own: for example [`crate::colebrook()`], [`crate::haaland()`] or [`crate::moody()`].
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`friction_factor`] uses Clamond above the boundary.
/// [`crate::batch::friction_factor_with_batch`] processes slices with one method.
pub fn friction_factor_with<T: Float>(method: Method, re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    if re < T::from_f64(LAMINAR_TRANSITION_PIPE) {
        return crate::laminar::laminar(re);
    }
    match method {
        Method::Laminar => crate::laminar::laminar(re),
        Method::Colebrook => crate::colebrook::colebrook(re, ed),
        Method::Clamond => crate::limits::clamond(re, ed),
        Method::Blasius => crate::limits::blasius(re),
        Method::PrandtlVonKarmanNikuradse => crate::limits::prandtl_von_karman_nikuradse(re),
        Method::VonKarman => crate::limits::von_karman(ed),
        Method::Moody => crate::explicit_1947_1973::moody(re, ed),
        Method::Alshul1952 => crate::explicit_1947_1973::alshul_1952(re, ed),
        Method::Wood1966 => crate::explicit_1947_1973::wood_1966(re, ed),
        Method::Churchill1973 => crate::explicit_1947_1973::churchill_1973(re, ed),
        Method::Eck1973 => crate::explicit_1947_1973::eck_1973(re, ed),
        Method::Jain1976 => crate::explicit_1976_1980::jain_1976(re, ed),
        Method::SwameeJain1976 => crate::explicit_1976_1980::swamee_jain_1976(re, ed),
        Method::Churchill1977 => crate::explicit_1976_1980::churchill_1977(re, ed),
        Method::Chen1979 => crate::explicit_1976_1980::chen_1979(re, ed),
        Method::Round1980 => crate::explicit_1976_1980::round_1980(re, ed),
        Method::Shacham1980 => crate::explicit_1980_1983::shacham_1980(re, ed),
        Method::Barr1981 => crate::explicit_1980_1983::barr_1981(re, ed),
        Method::ZigrangSylvester1 => crate::explicit_1980_1983::zigrang_sylvester_1(re, ed),
        Method::ZigrangSylvester2 => crate::explicit_1980_1983::zigrang_sylvester_2(re, ed),
        Method::Haaland => crate::explicit_1980_1983::haaland(re, ed),
        Method::Serghides1 => crate::explicit_1984_2002::serghides_1(re, ed),
        Method::Serghides2 => crate::explicit_1984_2002::serghides_2(re, ed),
        Method::Tsal1989 => crate::explicit_1984_2002::tsal_1989(re, ed),
        Method::Manadilli1997 => crate::explicit_1984_2002::manadilli_1997(re, ed),
        Method::Romeo2002 => crate::explicit_1984_2002::romeo_2002(re, ed),
        Method::SonnadGoudar2006 => crate::explicit_2006_2009::sonnad_goudar_2006(re, ed),
        Method::RaoKumar2007 => crate::explicit_2006_2009::rao_kumar_2007(re, ed),
        Method::Buzzelli2008 => crate::explicit_2006_2009::buzzelli_2008(re, ed),
        Method::AvciKaragoz2009 => crate::explicit_2006_2009::avci_karagoz_2009(re, ed),
        Method::Papaevangelo2010 => crate::explicit_2010_2011::papaevangelo_2010(re, ed),
        Method::Brkic2011One => crate::explicit_2010_2011::brkic_2011_1(re, ed),
        Method::Brkic2011Two => crate::explicit_2010_2011::brkic_2011_2(re, ed),
        Method::Fang2011 => crate::explicit_2010_2011::fang_2011(re, ed),
    }
}
