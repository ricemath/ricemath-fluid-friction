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
    ///
    /// # References
    ///
    /// Method: `docs/methods/dispatch.md#methodname`.
    ///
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

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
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
///
/// # References
///
/// Method: `docs/methods/dispatch.md#friction_factor`.
///
/// - `avila2011`: Avila (2011), DOI `10.1126/science.1203223`; range; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function friction_factor (docstring and code)`; read.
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
///
/// # References
///
/// Method: `docs/methods/dispatch.md#friction_factor_with`.
///
/// - `avila2011`: Avila (2011), DOI `10.1126/science.1203223`; range; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function friction_factor (docstring and code)`; read.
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

use crate::uncertain::{
    Measured, Propagated, Range, Spec, Unavailable, Uncertain, UncertainError, check_corr,
    check_sd, finish,
};

type Prop2<T> = Propagated<T, 2>;

/// A result of one input as a result of `(re, ed)`: the slope of the other input is 0.
fn lift<T: Float>(p: Propagated<T, 1>, index: usize) -> Prop2<T> {
    let mut gradient = [T::ZERO; 2];
    if let Some(g) = gradient.get_mut(index) {
        *g = p.gradient[0];
    }
    Propagated {
        output: p.output,
        gradient,
    }
}

/// The turbulent method with the gradient (the `_propagate` form of the method).
fn method_propagate<T: Float>(
    method: Method,
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Prop2<T>, UncertainError> {
    Ok(match method {
        Method::Laminar => lift(crate::laminar::laminar_propagate([x[0]], [sd[0]], None)?, 0),
        Method::Colebrook => crate::colebrook::colebrook_propagate(x, sd, corr)?,
        Method::Clamond => crate::limits::clamond_propagate(x, sd, corr)?,
        Method::Blasius => lift(crate::limits::blasius_propagate([x[0]], [sd[0]], None)?, 0),
        Method::PrandtlVonKarmanNikuradse => lift(
            crate::limits::prandtl_von_karman_nikuradse_propagate([x[0]], [sd[0]], None)?,
            0,
        ),
        Method::VonKarman => lift(
            crate::limits::von_karman_propagate([x[1]], [sd[1]], None)?,
            1,
        ),
        Method::Moody => crate::explicit_1947_1973::moody_propagate(x, sd, corr)?,
        Method::Alshul1952 => crate::explicit_1947_1973::alshul_1952_propagate(x, sd, corr)?,
        Method::Wood1966 => crate::explicit_1947_1973::wood_1966_propagate(x, sd, corr)?,
        Method::Churchill1973 => crate::explicit_1947_1973::churchill_1973_propagate(x, sd, corr)?,
        Method::Eck1973 => crate::explicit_1947_1973::eck_1973_propagate(x, sd, corr)?,
        Method::Jain1976 => crate::explicit_1976_1980::jain_1976_propagate(x, sd, corr)?,
        Method::SwameeJain1976 => {
            crate::explicit_1976_1980::swamee_jain_1976_propagate(x, sd, corr)?
        }
        Method::Churchill1977 => crate::explicit_1976_1980::churchill_1977_propagate(x, sd, corr)?,
        Method::Chen1979 => crate::explicit_1976_1980::chen_1979_propagate(x, sd, corr)?,
        Method::Round1980 => crate::explicit_1976_1980::round_1980_propagate(x, sd, corr)?,
        Method::Shacham1980 => crate::explicit_1980_1983::shacham_1980_propagate(x, sd, corr)?,
        Method::Barr1981 => crate::explicit_1980_1983::barr_1981_propagate(x, sd, corr)?,
        Method::ZigrangSylvester1 => {
            crate::explicit_1980_1983::zigrang_sylvester_1_propagate(x, sd, corr)?
        }
        Method::ZigrangSylvester2 => {
            crate::explicit_1980_1983::zigrang_sylvester_2_propagate(x, sd, corr)?
        }
        Method::Haaland => crate::explicit_1980_1983::haaland_propagate(x, sd, corr)?,
        Method::Serghides1 => crate::explicit_1984_2002::serghides_1_propagate(x, sd, corr)?,
        Method::Serghides2 => crate::explicit_1984_2002::serghides_2_propagate(x, sd, corr)?,
        Method::Tsal1989 => crate::explicit_1984_2002::tsal_1989_propagate(x, sd, corr)?,
        Method::Manadilli1997 => crate::explicit_1984_2002::manadilli_1997_propagate(x, sd, corr)?,
        Method::Romeo2002 => crate::explicit_1984_2002::romeo_2002_propagate(x, sd, corr)?,
        Method::SonnadGoudar2006 => {
            crate::explicit_2006_2009::sonnad_goudar_2006_propagate(x, sd, corr)?
        }
        Method::RaoKumar2007 => crate::explicit_2006_2009::rao_kumar_2007_propagate(x, sd, corr)?,
        Method::Buzzelli2008 => crate::explicit_2006_2009::buzzelli_2008_propagate(x, sd, corr)?,
        Method::AvciKaragoz2009 => {
            crate::explicit_2006_2009::avci_karagoz_2009_propagate(x, sd, corr)?
        }
        Method::Papaevangelo2010 => {
            crate::explicit_2010_2011::papaevangelo_2010_propagate(x, sd, corr)?
        }
        Method::Brkic2011One => crate::explicit_2010_2011::brkic_2011_1_propagate(x, sd, corr)?,
        Method::Brkic2011Two => crate::explicit_2010_2011::brkic_2011_2_propagate(x, sd, corr)?,
        Method::Fang2011 => crate::explicit_2010_2011::fang_2011_propagate(x, sd, corr)?,
    })
}

/// The turbulent method as a result with a standard deviation (the `_u` form of the method).
type OneU<T> = fn(Measured<T>) -> Result<Uncertain<T>, UncertainError>;
type TwoU<T> = fn(Measured<T>, Measured<T>) -> Result<Uncertain<T>, UncertainError>;

fn one<T: Float>(f: OneU<T>, x: T, sd: T) -> Result<Uncertain<T>, UncertainError> {
    f(Measured::new(x, sd)?)
}

fn two<T: Float>(f: TwoU<T>, x: [T; 2], sd: [T; 2]) -> Result<Uncertain<T>, UncertainError> {
    f(Measured::new(x[0], sd[0])?, Measured::new(x[1], sd[1])?)
}

fn method_u<T: Float>(
    method: Method,
    x: [T; 2],
    sd: [T; 2],
) -> Result<Uncertain<T>, UncertainError> {
    match method {
        Method::Laminar => one(crate::laminar::laminar_u, x[0], sd[0]),
        Method::Colebrook => two(crate::colebrook::colebrook_u, x, sd),
        Method::Clamond => two(crate::limits::clamond_u, x, sd),
        Method::Blasius => one(crate::limits::blasius_u, x[0], sd[0]),
        Method::PrandtlVonKarmanNikuradse => {
            one(crate::limits::prandtl_von_karman_nikuradse_u, x[0], sd[0])
        }
        Method::VonKarman => one(crate::limits::von_karman_u, x[1], sd[1]),
        Method::Moody => two(crate::explicit_1947_1973::moody_u, x, sd),
        Method::Alshul1952 => two(crate::explicit_1947_1973::alshul_1952_u, x, sd),
        Method::Wood1966 => two(crate::explicit_1947_1973::wood_1966_u, x, sd),
        Method::Churchill1973 => two(crate::explicit_1947_1973::churchill_1973_u, x, sd),
        Method::Eck1973 => two(crate::explicit_1947_1973::eck_1973_u, x, sd),
        Method::Jain1976 => two(crate::explicit_1976_1980::jain_1976_u, x, sd),
        Method::SwameeJain1976 => two(crate::explicit_1976_1980::swamee_jain_1976_u, x, sd),
        Method::Churchill1977 => two(crate::explicit_1976_1980::churchill_1977_u, x, sd),
        Method::Chen1979 => two(crate::explicit_1976_1980::chen_1979_u, x, sd),
        Method::Round1980 => two(crate::explicit_1976_1980::round_1980_u, x, sd),
        Method::Shacham1980 => two(crate::explicit_1980_1983::shacham_1980_u, x, sd),
        Method::Barr1981 => two(crate::explicit_1980_1983::barr_1981_u, x, sd),
        Method::ZigrangSylvester1 => two(crate::explicit_1980_1983::zigrang_sylvester_1_u, x, sd),
        Method::ZigrangSylvester2 => two(crate::explicit_1980_1983::zigrang_sylvester_2_u, x, sd),
        Method::Haaland => two(crate::explicit_1980_1983::haaland_u, x, sd),
        Method::Serghides1 => two(crate::explicit_1984_2002::serghides_1_u, x, sd),
        Method::Serghides2 => two(crate::explicit_1984_2002::serghides_2_u, x, sd),
        Method::Tsal1989 => two(crate::explicit_1984_2002::tsal_1989_u, x, sd),
        Method::Manadilli1997 => two(crate::explicit_1984_2002::manadilli_1997_u, x, sd),
        Method::Romeo2002 => two(crate::explicit_1984_2002::romeo_2002_u, x, sd),
        Method::SonnadGoudar2006 => two(crate::explicit_2006_2009::sonnad_goudar_2006_u, x, sd),
        Method::RaoKumar2007 => two(crate::explicit_2006_2009::rao_kumar_2007_u, x, sd),
        Method::Buzzelli2008 => two(crate::explicit_2006_2009::buzzelli_2008_u, x, sd),
        Method::AvciKaragoz2009 => two(crate::explicit_2006_2009::avci_karagoz_2009_u, x, sd),
        Method::Papaevangelo2010 => two(crate::explicit_2010_2011::papaevangelo_2010_u, x, sd),
        Method::Brkic2011One => two(crate::explicit_2010_2011::brkic_2011_1_u, x, sd),
        Method::Brkic2011Two => two(crate::explicit_2010_2011::brkic_2011_2_u, x, sd),
        Method::Fang2011 => two(crate::explicit_2010_2011::fang_2011_u, x, sd),
    }
}

/// Selects the method and the branch as `friction_factor_with` does, with the seam at
/// `Re = 2040`. `strict` is true for the `_propagate` form.
fn run_dispatch<T: Float>(
    method: Method,
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Prop2<T>, UncertainError> {
    let names = ["re", "ed"];
    check_sd(&sd, &names)?;
    check_corr(corr)?;
    let value = friction_factor_with(method, x[0], x[1])?;
    let (re, u_re) = (x[0].to_f64(), sd[0].to_f64());
    let near = (re - LAMINAR_TRANSITION_PIPE).abs() <= 2.0 * u_re;
    if re >= LAMINAR_TRANSITION_PIPE && !near && !strict {
        let output = method_u(method, x, sd)?;
        return Ok(Propagated {
            output,
            gradient: [T::ZERO; 2],
        });
    }
    let ranges = [
        Range::new("re", 0.0, true, f64::INFINITY, true),
        Range::new("ed", 0.0, false, f64::INFINITY, true),
    ];
    let lam = crate::laminar::laminar_propagate([x[0]], [sd[0]], None)?;
    let lam_g = [lam.gradient[0].to_f64(), 0.0];
    if !near {
        if re < LAMINAR_TRANSITION_PIPE {
            let spec = Spec {
                names: &names,
                ranges: &ranges,
                seam: None,
                strict,
            };
            return finish(value, &x, &sd, corr, lam_g, &spec);
        }
        return method_propagate(method, x, sd, corr);
    }
    // Near the seam: both sides need a value and the full gradient. The decision quantity is
    // `re`, so the test above uses the standard deviation of `re`.
    let turb = method_propagate(method, x, sd, corr).map_err(|e| match e {
        UncertainError::Plain(_) => UncertainError::Unavailable(Unavailable {
            reason: "the method has no value on the other side of Re = 2040",
        }),
        other => other,
    })?;
    let turb_g = [turb.gradient[0].to_f64(), turb.gradient[1].to_f64()];
    let sides = [
        (turb.output.value.to_f64(), turb_g),
        (lam.output.value.to_f64(), lam_g),
    ];
    let g = if re < LAMINAR_TRANSITION_PIPE {
        lam_g
    } else {
        turb_g
    };
    let spec = Spec {
        names: &names,
        ranges: &ranges,
        seam: Some(("re", &sides[..])),
        strict,
    };
    finish(value, &x, &sd, corr, g, &spec)
}

/// Like [`friction_factor_with`], with a standard deviation for `re` and `ed`.
///
/// The value has the same bits as the plain result. Within 2 standard deviations of
/// `Re = 2040` the formula changes: at a corner (a step of at most 1 % of the standard
/// deviation) the result has the warning `near_limit` naming `re`; at a jump the output is
/// unavailable and the function gives an error. The seams of the chosen method also apply.
///
/// # Usage
///
/// You have a method and measured `re` and `ed`, and you want the friction factor with its uncertainty. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`] for a bad standard deviation, for an error of the plain call, or when
/// the slope is not finite or the formula has a jump.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{Method, friction_factor_with_u, uncertain::Measured};
/// let re = Measured::new(1e5_f64, 1e3).unwrap();
/// let ed = Measured::new(1e-4_f64, 1e-5).unwrap();
/// let r = friction_factor_with_u(Method::Colebrook, re, ed).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`friction_factor_with`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `friction_factor_with`; see its references.
pub fn friction_factor_with_u<T: Float>(
    method: Method,
    re: Measured<T>,
    ed: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_dispatch(
        method,
        [re.value(), ed.value()],
        [re.std_dev(), ed.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// Like [`friction_factor_with`], with arrays of values and standard deviations, an optional
/// correlation matrix, and the gradient.
///
/// The gradient holds the partial derivative of each input, also of an exact input. The
/// matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.
///
/// # Usage
///
/// You want the gradient, or a correlation between `re` and `ed`. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`], also for a matrix that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{Method, friction_factor_with_propagate};
/// let p = friction_factor_with_propagate(Method::Colebrook, [1e5_f64, 1e-4], [1e3, 1e-5], None)
///     .unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # See also
///
/// - [`friction_factor_with`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `friction_factor_with`; see its references.
pub fn friction_factor_with_propagate<T: Float>(
    method: Method,
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    run_dispatch(method, x, std_dev, correlation, true)
}

/// Like [`friction_factor`], with a standard deviation for `re` and `ed`; the method is
/// Clamond. See [`friction_factor_with_u`].
///
/// # Usage
///
/// You want the friction factor of the default method with its uncertainty. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`], as for [`friction_factor_with_u`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{friction_factor_u, uncertain::Measured};
/// let re = Measured::new(1e5_f64, 1e3).unwrap();
/// let ed = Measured::new(1e-4_f64, 1e-5).unwrap();
/// assert!(friction_factor_u(re, ed).unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`friction_factor`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `friction_factor`; see its references.
pub fn friction_factor_u<T: Float>(
    re: Measured<T>,
    ed: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    friction_factor_with_u(Method::Clamond, re, ed)
}

/// Like [`friction_factor`], with arrays of values and standard deviations, an optional
/// correlation matrix, and the gradient. See [`friction_factor_with_propagate`].
///
/// # Usage
///
/// You want the gradient of the default method, or a correlation between `re` and `ed`. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`], also for a matrix that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::friction_factor_propagate;
/// let p = friction_factor_propagate([1e5_f64, 1e-4], [1e3, 1e-5], None).unwrap();
/// assert!(p.gradient[1] > 0.0);
/// ```
///
/// # See also
///
/// - [`friction_factor`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `friction_factor`; see its references.
pub fn friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    friction_factor_with_propagate(Method::Clamond, x, std_dev, correlation)
}

#[rustfmt::skip]
#[path = "generated/dispatch.rs"]
mod forms;
pub use forms::*;
