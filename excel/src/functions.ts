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
