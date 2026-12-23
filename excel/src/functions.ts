import { FrictionError, METHODS } from "../../wasm/js/fluid-friction.js";
import { call, engine } from "./engine.ts";

/**
 * Calculates the Darcy friction factor, using laminar flow below Re = 2040, else Clamond.
 * @customfunction FRICTION_FACTOR
 * @param re Reynolds number (dimensionless), finite and positive.
 * @param ed Relative roughness (dimensionless), finite and nonnegative.
 * @returns Darcy friction factor (dimensionless).
 */
export function frictionFactor(re: number, ed: number): number {
  return call(() => engine().f64.friction_factor(re, ed));
}

/**
 * Calculates the Darcy friction factor using a named method (case-insensitive).
 * @customfunction FRICTION_FACTOR_WITH
 * @param method Method name from METHODS (dimensionless text).
 * @param re Reynolds number (dimensionless), finite and positive.
 * @param ed Relative roughness (dimensionless), finite and nonnegative.
 * @returns Darcy friction factor (dimensionless).
 */
export function frictionFactorWith(method: string, re: number, ed: number): number {
  return call(() => {
    const selected = METHODS.find((name) => name === method.toLowerCase());
    if (selected === undefined) throw new FrictionError(6, "unknown_method", "method");
    return engine().f64.friction_factor_with(selected, re, ed);
  });
}

/**
 * Calculates Darcy-Weisbach pressure drop from a Darcy factor and mean velocity.
 * @customfunction DARCY_WEISBACH
 * @param fd Darcy friction factor (dimensionless), finite and positive.
 * @param l Pipe length (m), finite and positive.
 * @param d Pipe diameter (m), finite and positive.
 * @param rho Density (kg/m³), finite and positive.
 * @param v Mean velocity (m/s), finite and nonnegative; zero gives no value.
 * @returns Pressure drop (Pa).
 */
export function darcyWeisbach(fd: number, l: number, d: number, rho: number, v: number): number {
  return call(() => engine().f64.darcy_weisbach(fd, l, d, rho, v));
}

/**
 * Calculates single-phase pipe pressure drop using the default friction factor.
 * @customfunction ONE_PHASE_DP
 * @param m Mass flow (kg/s), finite and positive.
 * @param rho Density (kg/m³), finite and positive.
 * @param mu Dynamic viscosity (Pa s), finite and positive.
 * @param d Pipe diameter (m), finite and positive.
 * @param roughness Absolute roughness (m), finite and nonnegative.
 * @param l Pipe length (m), finite and positive.
 * @returns Pressure drop (Pa).
 */
export function onePhaseDp(
  m: number,
  rho: number,
  mu: number,
  d: number,
  roughness: number,
  l: number,
): number {
  return call(() => engine().f64.one_phase_dp(m, rho, mu, d, roughness, l));
}

/**
 * Calculates the Darcy friction factor of laminar flow, 64 / Re.
 * @customfunction LAMINAR
 * @param re Reynolds number (-), finite and positive.
 * @returns Darcy friction factor (-).
 */
export function laminar(re: number): number {
  return call(() => engine().f64.laminar(re));
}

/**
 * Calculates the Darcy friction factor with the Colebrook equation, solved exactly.
 * @customfunction COLEBROOK
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative below 3.7.
 * @returns Darcy friction factor (-).
 */
export function colebrook(re: number, ed: number): number {
  return call(() => engine().f64.colebrook(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Clamond two-step solution of Colebrook.
 * @customfunction CLAMOND
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function clamond(re: number, ed: number): number {
  return call(() => engine().f64.clamond(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Blasius smooth-pipe correlation.
 * @customfunction BLASIUS
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @returns Darcy friction factor (-).
 */
export function blasius(re: number): number {
  return call(() => engine().f64.blasius(re));
}

/**
 * Calculates the Darcy friction factor with the Prandtl-von Karman-Nikuradse smooth-pipe correlation.
 * @customfunction PRANDTL_VON_KARMAN_NIKURADSE
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @returns Darcy friction factor (-).
 */
export function prandtlVonKarmanNikuradse(re: number): number {
  return call(() => engine().f64.prandtl_von_karman_nikuradse(re));
}

/**
 * Calculates the Darcy friction factor with the von Karman rough-pipe correlation.
 * @customfunction VON_KARMAN
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function vonKarman(ed: number): number {
  return call(() => engine().f64.von_karman(ed));
}

/**
 * Calculates the Darcy friction factor with the Moody correlation.
 * @customfunction MOODY
 * @param re Reynolds number (-), stated range 4000 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to below 0.01.
 * @returns Darcy friction factor (-).
 */
export function moody(re: number, ed: number): number {
  return call(() => engine().f64.moody(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Alshul (1952) correlation.
 * @customfunction ALSHUL_1952
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function alshul1952(re: number, ed: number): number {
  return call(() => engine().f64.alshul_1952(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Wood (1966) correlation.
 * @customfunction WOOD_1966
 * @param re Reynolds number (-), stated range 4000 to 5e7.
 * @param ed relative roughness e/D (-), stated range 1e-5 to 0.04.
 * @returns Darcy friction factor (-).
 */
export function wood1966(re: number, ed: number): number {
  return call(() => engine().f64.wood_1966(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Churchill (1973) correlation.
 * @customfunction CHURCHILL_1973
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function churchill1973(re: number, ed: number): number {
  return call(() => engine().f64.churchill_1973(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Eck (1973) correlation.
 * @customfunction ECK_1973
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function eck1973(re: number, ed: number): number {
  return call(() => engine().f64.eck_1973(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Jain (1976) correlation.
 * @customfunction JAIN_1976
 * @param re Reynolds number (-), stated range 5e3 to 1e7.
 * @param ed relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function jain1976(re: number, ed: number): number {
  return call(() => engine().f64.jain_1976(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Swamee-Jain (1976) correlation.
 * @customfunction SWAMEE_JAIN_1976
 * @param re Reynolds number (-), stated range 5e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function swameeJain1976(re: number, ed: number): number {
  return call(() => engine().f64.swamee_jain_1976(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Churchill (1977) correlation.
 * @customfunction CHURCHILL_1977
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function churchill1977(re: number, ed: number): number {
  return call(() => engine().f64.churchill_1977(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Chen (1979) correlation.
 * @customfunction CHEN_1979
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed relative roughness e/D (-), stated range 1e-7 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function chen1979(re: number, ed: number): number {
  return call(() => engine().f64.chen_1979(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Round (1980) correlation.
 * @customfunction ROUND_1980
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function round1980(re: number, ed: number): number {
  return call(() => engine().f64.round_1980(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Shacham (1980) correlation.
 * @customfunction SHACHAM_1980
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function shacham1980(re: number, ed: number): number {
  return call(() => engine().f64.shacham_1980(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Barr (1981) correlation.
 * @customfunction BARR_1981
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function barr1981(re: number, ed: number): number {
  return call(() => engine().f64.barr_1981(re, ed));
}

/**
 * Calculates the Darcy friction factor with the first Zigrang-Sylvester (1982) approximation.
 * @customfunction ZIGRANG_SYLVESTER_1
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function zigrangSylvester1(re: number, ed: number): number {
  return call(() => engine().f64.zigrang_sylvester_1(re, ed));
}

/**
 * Calculates the Darcy friction factor with the second Zigrang-Sylvester (1982) approximation.
 * @customfunction ZIGRANG_SYLVESTER_2
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function zigrangSylvester2(re: number, ed: number): number {
  return call(() => engine().f64.zigrang_sylvester_2(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Haaland (1983) correlation.
 * @customfunction HAALAND
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function haaland(re: number, ed: number): number {
  return call(() => engine().f64.haaland(re, ed));
}

/**
 * Calculates the Darcy friction factor with the first Serghides correlation.
 * @customfunction SERGHIDES_1
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function serghides1(re: number, ed: number): number {
  return call(() => engine().f64.serghides_1(re, ed));
}

/**
 * Calculates the Darcy friction factor with the second Serghides correlation.
 * @customfunction SERGHIDES_2
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function serghides2(re: number, ed: number): number {
  return call(() => engine().f64.serghides_2(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Tsal (1989) correlation.
 * @customfunction TSAL_1989
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function tsal1989(re: number, ed: number): number {
  return call(() => engine().f64.tsal_1989(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Manadilli (1997) correlation.
 * @customfunction MANADILLI_1997
 * @param re Reynolds number (-), stated range 5.245e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function manadilli1997(re: number, ed: number): number {
  return call(() => engine().f64.manadilli_1997(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Romeo (2002) correlation.
 * @customfunction ROMEO_2002
 * @param re Reynolds number (-), stated range 3e3 to 1.5e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function romeo2002(re: number, ed: number): number {
  return call(() => engine().f64.romeo_2002(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Sonnad-Goudar (2006) correlation.
 * @customfunction SONNAD_GOUDAR_2006
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function sonnadGoudar2006(re: number, ed: number): number {
  return call(() => engine().f64.sonnad_goudar_2006(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Rao-Kumar (2007) correlation.
 * @customfunction RAO_KUMAR_2007
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function raoKumar2007(re: number, ed: number): number {
  return call(() => engine().f64.rao_kumar_2007(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Buzzelli (2008) correlation.
 * @customfunction BUZZELLI_2008
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function buzzelli2008(re: number, ed: number): number {
  return call(() => engine().f64.buzzelli_2008(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Avci-Karagoz (2009) correlation.
 * @customfunction AVCI_KARAGOZ_2009
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function avciKaragoz2009(re: number, ed: number): number {
  return call(() => engine().f64.avci_karagoz_2009(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Papaevangelo (2010) correlation.
 * @customfunction PAPAEVANGELO_2010
 * @param re Reynolds number (-), stated range 1e4 to 1e7.
 * @param ed relative roughness e/D (-), stated range 1e-5 to 1e-3.
 * @returns Darcy friction factor (-).
 */
export function papaevangelo2010(re: number, ed: number): number {
  return call(() => engine().f64.papaevangelo_2010(re, ed));
}

/**
 * Calculates the Darcy friction factor with the first Brkic (2011) correlation.
 * @customfunction BRKIC_2011_1
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function brkic20111(re: number, ed: number): number {
  return call(() => engine().f64.brkic_2011_1(re, ed));
}

/**
 * Calculates the Darcy friction factor with the second Brkic (2011) correlation.
 * @customfunction BRKIC_2011_2
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
export function brkic20112(re: number, ed: number): number {
  return call(() => engine().f64.brkic_2011_2(re, ed));
}

/**
 * Calculates the Darcy friction factor with the Fang (2011) correlation.
 * @customfunction FANG_2011
 * @param re Reynolds number (-), stated range 3e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
export function fang2011(re: number, ed: number): number {
  return call(() => engine().f64.fang_2011(re, ed));
}

/**
 * Calculates the product of the Darcy friction factor and the Reynolds number for laminar flow in a rectangular duct.
 * @customfunction RECTANGULAR_LAMINAR_PRODUCT
 * @param aspectRatio Short side divided by long side (-), finite, above 0 and at most 1.
 * @returns Friction factor times Reynolds number (-), based on the hydraulic diameter.
 */
export function rectangularLaminarProduct(aspectRatio: number): number {
  return call(() => engine().f64.rectangular_laminar_product(aspectRatio));
}

/**
 * Calculates the product of the Darcy friction factor and the Reynolds number for laminar flow in a concentric annulus.
 * @customfunction ANNULAR_LAMINAR_PRODUCT
 * @param radiusRatio Inner radius divided by outer radius (-), finite, at least 0 and below 1.
 * @returns Friction factor times Reynolds number (-), based on the hydraulic diameter.
 */
export function annularLaminarProduct(radiusRatio: number): number {
  return call(() => engine().f64.annular_laminar_product(radiusRatio));
}

/**
 * Calculates the hydraulic diameter of a rectangular duct.
 * @customfunction RECTANGULAR_HYDRAULIC_DIAMETER
 * @param width Duct width (m), finite and positive.
 * @param height Duct height (m), finite and positive.
 * @returns Hydraulic diameter (m).
 */
export function rectangularHydraulicDiameter(width: number, height: number): number {
  return call(() => engine().f64.rectangular_hydraulic_diameter(width, height));
}

/**
 * Calculates the hydraulic diameter of a concentric annulus.
 * @customfunction ANNULAR_HYDRAULIC_DIAMETER
 * @param innerRadius Inner radius (m), finite and at least 0.
 * @param outerRadius Outer radius (m), finite and above the inner radius.
 * @returns Hydraulic diameter (m).
 */
export function annularHydraulicDiameter(innerRadius: number, outerRadius: number): number {
  return call(() => engine().f64.annular_hydraulic_diameter(innerRadius, outerRadius));
}

/**
 * Returns the Reynolds number below which the default friction factor uses laminar flow.
 * @customfunction LAMINAR_TRANSITION_PIPE
 * @returns Reynolds number (-), 2040.
 */
export function laminarTransitionPipe(): number {
  return call(() => {
    const getter = engine().exports["rm_friction_wasm_laminar_transition_pipe"];
    if (typeof getter !== "function") throw new Error("wasm getter missing");
    return (getter as () => number)();
  });
}
