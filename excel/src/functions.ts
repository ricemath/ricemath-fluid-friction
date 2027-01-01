import { FrictionError, METHODS } from "../../wasm/js/fluid-friction.js";
import { call, callU, engine } from "./engine.ts";
import type { UncertainRow } from "./engine.ts";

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
    const getter = engine().exports.rm_friction_wasm_laminar_transition_pipe;
    if (typeof getter !== "function") throw new Error("wasm getter missing");
    return (getter as () => number)();
  });
}

/** A standard deviation cell: a number, or empty (counts as 0). */
type Sd = number | null;

/**
 * Calculates the default Darcy friction factor from Re and e/D with standard deviations; gives one row of value, std_dev and note.
 * @customfunction FRICTION_FACTOR_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function frictionFactorU(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("friction_factor", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Darcy friction factor of a named method with standard deviations; gives one row of value, std_dev and note.
 * @customfunction FRICTION_FACTOR_WITH_U
 * @param method Method name from METHODS (dimensionless text).
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function frictionFactorWithU(
  method: string,
  re: number,
  ed: number,
  reSd: Sd,
  edSd: Sd,
): UncertainRow {
  return call(() => {
    const selected = METHODS.find((name) => name === method.toLowerCase());
    if (selected === undefined) throw new FrictionError(6, "unknown_method", "method");
    return callU("friction_factor_with", [re, ed], [reSd, edSd], [selected]);
  });
}

/**
 * Calculates Darcy-Weisbach pressure drop with standard deviations; gives one row of value, std_dev and note.
 * @customfunction DARCY_WEISBACH_U
 * @param fd Darcy friction factor (-), finite and positive.
 * @param l Pipe length (m), finite and positive.
 * @param d Pipe diameter (m), finite and positive.
 * @param rho Density (kg/m³), finite and positive.
 * @param v Mean velocity (m/s), finite and nonnegative.
 * @param fdSd Standard deviation of fd (-); empty counts as 0.
 * @param lSd Standard deviation of l (m); empty counts as 0.
 * @param dSd Standard deviation of d (m); empty counts as 0.
 * @param rhoSd Standard deviation of rho (kg/m³); empty counts as 0.
 * @param vSd Standard deviation of v (m/s); empty counts as 0.
 * @returns One row: value, std_dev (Pa), note.
 */
export function darcyWeisbachU(
  fd: number,
  l: number,
  d: number,
  rho: number,
  v: number,
  fdSd: Sd,
  lSd: Sd,
  dSd: Sd,
  rhoSd: Sd,
  vSd: Sd,
): UncertainRow {
  return callU("darcy_weisbach", [fd, l, d, rho, v], [fdSd, lSd, dSd, rhoSd, vSd]);
}

/**
 * Calculates single-phase pipe pressure drop with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ONE_PHASE_DP_U
 * @param m Mass flow (kg/s), finite and positive.
 * @param rho Density (kg/m³), finite and positive.
 * @param mu Dynamic viscosity (Pa s), finite and positive.
 * @param d Pipe diameter (m), finite and positive.
 * @param roughness Absolute roughness (m), finite and nonnegative.
 * @param l Pipe length (m), finite and positive.
 * @param mSd Standard deviation of m (kg/s); empty counts as 0.
 * @param rhoSd Standard deviation of rho (kg/m³); empty counts as 0.
 * @param muSd Standard deviation of mu (Pa s); empty counts as 0.
 * @param dSd Standard deviation of d (m); empty counts as 0.
 * @param roughnessSd Standard deviation of roughness (m); empty counts as 0.
 * @param lSd Standard deviation of l (m); empty counts as 0.
 * @returns One row: value, std_dev (Pa), note.
 */
export function onePhaseDpU(
  m: number,
  rho: number,
  mu: number,
  d: number,
  roughness: number,
  l: number,
  mSd: Sd,
  rhoSd: Sd,
  muSd: Sd,
  dSd: Sd,
  roughnessSd: Sd,
  lSd: Sd,
): UncertainRow {
  return callU(
    "one_phase_dp",
    [m, rho, mu, d, roughness, l],
    [mSd, rhoSd, muSd, dSd, roughnessSd, lSd],
  );
}

/**
 * Calculates the laminar Darcy friction factor, 64 / Re, with a standard deviation; gives one row of value, std_dev and note.
 * @customfunction LAMINAR_U
 * @param re Reynolds number (-), finite and positive.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function laminarU(re: number, reSd: Sd): UncertainRow {
  return callU("laminar", [re], [reSd]);
}

/**
 * Calculates the Blasius smooth-pipe friction factor with a standard deviation; gives one row of value, std_dev and note.
 * @customfunction BLASIUS_U
 * @param re Reynolds number (-), finite and positive.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function blasiusU(re: number, reSd: Sd): UncertainRow {
  return callU("blasius", [re], [reSd]);
}

/**
 * Calculates the Prandtl-von Karman-Nikuradse smooth-pipe friction factor with a standard deviation; gives one row of value, std_dev and note.
 * @customfunction PRANDTL_VON_KARMAN_NIKURADSE_U
 * @param re Reynolds number (-), finite and positive.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function prandtlVonKarmanNikuradseU(re: number, reSd: Sd): UncertainRow {
  return callU("prandtl_von_karman_nikuradse", [re], [reSd]);
}

/**
 * Calculates the von Karman rough-pipe friction factor with a standard deviation; gives one row of value, std_dev and note.
 * @customfunction VON_KARMAN_U
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function vonKarmanU(ed: number, edSd: Sd): UncertainRow {
  return callU("von_karman", [ed], [edSd]);
}

/**
 * Calculates the Colebrook friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction COLEBROOK_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative below 3.7.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function colebrookU(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("colebrook", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Clamond friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction CLAMOND_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function clamondU(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("clamond", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Moody friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction MOODY_U
 * @param re Reynolds number (-), stated range 4000 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 0 to below 0.01.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function moodyU(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("moody", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Alshul (1952) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ALSHUL_1952_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function alshul1952U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("alshul_1952", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Wood (1966) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction WOOD_1966_U
 * @param re Reynolds number (-), stated range 4000 to 5e7.
 * @param ed Relative roughness e/D (-), stated range 1e-5 to 0.04.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function wood1966U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("wood_1966", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Churchill (1973) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction CHURCHILL_1973_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function churchill1973U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("churchill_1973", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Eck (1973) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ECK_1973_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function eck1973U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("eck_1973", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Jain (1976) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction JAIN_1976_U
 * @param re Reynolds number (-), stated range 5e3 to 1e7.
 * @param ed Relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function jain1976U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("jain_1976", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Swamee-Jain (1976) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction SWAMEE_JAIN_1976_U
 * @param re Reynolds number (-), stated range 5e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function swameeJain1976U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("swamee_jain_1976", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Churchill (1977) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction CHURCHILL_1977_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function churchill1977U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("churchill_1977", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Chen (1979) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction CHEN_1979_U
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed Relative roughness e/D (-), stated range 1e-7 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function chen1979U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("chen_1979", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Round (1980) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ROUND_1980_U
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function round1980U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("round_1980", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Shacham (1980) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction SHACHAM_1980_U
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function shacham1980U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("shacham_1980", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Barr (1981) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction BARR_1981_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function barr1981U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("barr_1981", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the first Zigrang-Sylvester friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ZIGRANG_SYLVESTER_1_U
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function zigrangSylvester1U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("zigrang_sylvester_1", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the second Zigrang-Sylvester friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ZIGRANG_SYLVESTER_2_U
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function zigrangSylvester2U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("zigrang_sylvester_2", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Haaland friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction HAALAND_U
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function haalandU(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("haaland", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the first Serghides friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction SERGHIDES_1_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function serghides1U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("serghides_1", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the second Serghides friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction SERGHIDES_2_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function serghides2U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("serghides_2", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Tsal (1989) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction TSAL_1989_U
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 0 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function tsal1989U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("tsal_1989", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Manadilli (1997) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction MANADILLI_1997_U
 * @param re Reynolds number (-), stated range 5.245e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 0 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function manadilli1997U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("manadilli_1997", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Romeo (2002) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ROMEO_2002_U
 * @param re Reynolds number (-), stated range 3e3 to 1.5e8.
 * @param ed Relative roughness e/D (-), stated range 0 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function romeo2002U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("romeo_2002", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Sonnad-Goudar (2006) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction SONNAD_GOUDAR_2006_U
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function sonnadGoudar2006U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("sonnad_goudar_2006", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Rao-Kumar (2007) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction RAO_KUMAR_2007_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function raoKumar2007U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("rao_kumar_2007", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Buzzelli (2008) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction BUZZELLI_2008_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function buzzelli2008U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("buzzelli_2008", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Avci-Karagoz (2009) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction AVCI_KARAGOZ_2009_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function avciKaragoz2009U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("avci_karagoz_2009", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Papaevangelo (2010) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction PAPAEVANGELO_2010_U
 * @param re Reynolds number (-), stated range 1e4 to 1e7.
 * @param ed Relative roughness e/D (-), stated range 1e-5 to 1e-3.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function papaevangelo2010U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("papaevangelo_2010", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the first Brkic (2011) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction BRKIC_2011_1_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function brkic20111U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("brkic_2011_1", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the second Brkic (2011) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction BRKIC_2011_2_U
 * @param re Reynolds number (-), finite and positive.
 * @param ed Relative roughness e/D (-), finite and nonnegative.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function brkic20112U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("brkic_2011_2", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the Fang (2011) friction factor with standard deviations; gives one row of value, std_dev and note.
 * @customfunction FANG_2011_U
 * @param re Reynolds number (-), stated range 3e3 to 1e8.
 * @param ed Relative roughness e/D (-), stated range 0 to 5e-2.
 * @param reSd Standard deviation of re (-); empty counts as 0.
 * @param edSd Standard deviation of ed (-); empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function fang2011U(re: number, ed: number, reSd: Sd, edSd: Sd): UncertainRow {
  return callU("fang_2011", [re, ed], [reSd, edSd]);
}

/**
 * Calculates the hydraulic diameter of a rectangular duct with standard deviations; gives one row of value, std_dev and note.
 * @customfunction RECTANGULAR_HYDRAULIC_DIAMETER_U
 * @param width Duct width (m), finite and positive.
 * @param height Duct height (m), finite and positive.
 * @param widthSd Standard deviation of width (m); empty counts as 0.
 * @param heightSd Standard deviation of height (m); empty counts as 0.
 * @returns One row: value, std_dev (m), note.
 */
export function rectangularHydraulicDiameterU(
  width: number,
  height: number,
  widthSd: Sd,
  heightSd: Sd,
): UncertainRow {
  return callU("rectangular_hydraulic_diameter", [width, height], [widthSd, heightSd]);
}

/**
 * Calculates the hydraulic diameter of a concentric annulus with standard deviations; gives one row of value, std_dev and note.
 * @customfunction ANNULAR_HYDRAULIC_DIAMETER_U
 * @param innerRadius Inner radius (m), finite and at least 0.
 * @param outerRadius Outer radius (m), finite and above the inner radius.
 * @param innerRadiusSd Standard deviation of innerRadius (m); empty counts as 0.
 * @param outerRadiusSd Standard deviation of outerRadius (m); empty counts as 0.
 * @returns One row: value, std_dev (m), note.
 */
export function annularHydraulicDiameterU(
  innerRadius: number,
  outerRadius: number,
  innerRadiusSd: Sd,
  outerRadiusSd: Sd,
): UncertainRow {
  return callU(
    "annular_hydraulic_diameter",
    [innerRadius, outerRadius],
    [innerRadiusSd, outerRadiusSd],
  );
}

/**
 * Returns the number of supported friction methods.
 * @customfunction METHOD_COUNT
 * @returns Number of methods (dimensionless).
 */
export function methodCount(): number {
  return METHODS.length;
}

/**
 * Returns the name of a friction method by its zero-based index.
 * @customfunction METHOD_NAME
 * @param method Method index (dimensionless integer), from 0 to METHOD_COUNT minus 1.
 * @returns Method name (text).
 */
export function methodName(method: number): string {
  return call(() => {
    const name = METHODS[method];
    if (!Number.isInteger(method) || name === undefined)
      throw new FrictionError(6, "unknown_method", "method");
    return name;
  });
}
