import type { NumberForms } from "./number-forms.js";
export type { Exact, NumberForms, Ratio } from "./number-forms.js";
export declare const STATUS: {
  readonly OK: 0;
  readonly INVALID_INPUT: 1;
  readonly NO_VALUE: 2;
  readonly NULL_POINTER: 3;
  readonly PANIC: 4;
  readonly UNKNOWN_ERROR: 5;
  readonly UNKNOWN_METHOD: 6;
};
export declare const METHODS: readonly MethodName[];
export declare const LAMINAR_TRANSITION_PIPE: number;
export declare class FrictionError extends Error {
  name: string;
  status: number;
  code: string;
  input: string | null;
  detail: string | null;
  constructor(status: number, code: string, input: string | null);
}
export declare const WASM_FILE: "ricemath_fluid_friction_wasm.wasm";
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<FluidFriction>;

export type MethodName =
  | "laminar"
  | "colebrook"
  | "clamond"
  | "blasius"
  | "prandtl_von_karman_nikuradse"
  | "von_karman"
  | "moody"
  | "alshul_1952"
  | "wood_1966"
  | "churchill_1973"
  | "eck_1973"
  | "jain_1976"
  | "swamee_jain_1976"
  | "churchill_1977"
  | "chen_1979"
  | "round_1980"
  | "shacham_1980"
  | "barr_1981"
  | "zigrang_sylvester_1"
  | "zigrang_sylvester_2"
  | "haaland"
  | "serghides_1"
  | "serghides_2"
  | "tsal_1989"
  | "manadilli_1997"
  | "romeo_2002"
  | "sonnad_goudar_2006"
  | "rao_kumar_2007"
  | "buzzelli_2008"
  | "avci_karagoz_2009"
  | "papaevangelo_2010"
  | "brkic_2011_1"
  | "brkic_2011_2"
  | "fang_2011";

/** A measured input: its value and one standard deviation, in the units of the value. */
export interface Measured {
  value: number;
  stdDev: number;
}
export type Measurable = number | Measured;
export interface MeasuredWarning {
  kind: "near_limit";
  input: string | null;
}
export interface MeasuredResult {
  value: number;
  stdDev: number;
  gradient: number[];
  warnings: MeasuredWarning[];
}

export interface PipePressureDropInput {
  volume_flow: number;
  density: number;
  viscosity: number;
  diameter: number;
  roughness: number;
  length: number;
  gravity: number;
}

export interface PipePressureDrop {
  velocity: number;
  reynolds: number;
  relative_roughness: number;
  regime: "laminar" | "turbulent";
  friction_factor: number;
  pressure_drop: number;
  head_loss: number;
  pressure_gradient: number;
  pumping_power: number;
}

export interface Functions {
  laminar(re: number): number;
  laminar(re: Measurable): MeasuredResult;
  colebrook(re: number, ed: number): number;
  colebrook(re: Measurable, ed: Measurable): MeasuredResult;
  clamond(re: number, ed: number): number;
  clamond(re: Measurable, ed: Measurable): MeasuredResult;
  blasius(re: number): number;
  blasius(re: Measurable): MeasuredResult;
  prandtl_von_karman_nikuradse(re: number): number;
  prandtl_von_karman_nikuradse(re: Measurable): MeasuredResult;
  von_karman(ed: number): number;
  von_karman(ed: Measurable): MeasuredResult;
  moody(re: number, ed: number): number;
  moody(re: Measurable, ed: Measurable): MeasuredResult;
  alshul_1952(re: number, ed: number): number;
  alshul_1952(re: Measurable, ed: Measurable): MeasuredResult;
  wood_1966(re: number, ed: number): number;
  wood_1966(re: Measurable, ed: Measurable): MeasuredResult;
  churchill_1973(re: number, ed: number): number;
  churchill_1973(re: Measurable, ed: Measurable): MeasuredResult;
  eck_1973(re: number, ed: number): number;
  eck_1973(re: Measurable, ed: Measurable): MeasuredResult;
  jain_1976(re: number, ed: number): number;
  jain_1976(re: Measurable, ed: Measurable): MeasuredResult;
  swamee_jain_1976(re: number, ed: number): number;
  swamee_jain_1976(re: Measurable, ed: Measurable): MeasuredResult;
  churchill_1977(re: number, ed: number): number;
  churchill_1977(re: Measurable, ed: Measurable): MeasuredResult;
  chen_1979(re: number, ed: number): number;
  chen_1979(re: Measurable, ed: Measurable): MeasuredResult;
  round_1980(re: number, ed: number): number;
  round_1980(re: Measurable, ed: Measurable): MeasuredResult;
  shacham_1980(re: number, ed: number): number;
  shacham_1980(re: Measurable, ed: Measurable): MeasuredResult;
  barr_1981(re: number, ed: number): number;
  barr_1981(re: Measurable, ed: Measurable): MeasuredResult;
  zigrang_sylvester_1(re: number, ed: number): number;
  zigrang_sylvester_1(re: Measurable, ed: Measurable): MeasuredResult;
  zigrang_sylvester_2(re: number, ed: number): number;
  zigrang_sylvester_2(re: Measurable, ed: Measurable): MeasuredResult;
  haaland(re: number, ed: number): number;
  haaland(re: Measurable, ed: Measurable): MeasuredResult;
  serghides_1(re: number, ed: number): number;
  serghides_1(re: Measurable, ed: Measurable): MeasuredResult;
  serghides_2(re: number, ed: number): number;
  serghides_2(re: Measurable, ed: Measurable): MeasuredResult;
  tsal_1989(re: number, ed: number): number;
  tsal_1989(re: Measurable, ed: Measurable): MeasuredResult;
  manadilli_1997(re: number, ed: number): number;
  manadilli_1997(re: Measurable, ed: Measurable): MeasuredResult;
  romeo_2002(re: number, ed: number): number;
  romeo_2002(re: Measurable, ed: Measurable): MeasuredResult;
  sonnad_goudar_2006(re: number, ed: number): number;
  sonnad_goudar_2006(re: Measurable, ed: Measurable): MeasuredResult;
  rao_kumar_2007(re: number, ed: number): number;
  rao_kumar_2007(re: Measurable, ed: Measurable): MeasuredResult;
  buzzelli_2008(re: number, ed: number): number;
  buzzelli_2008(re: Measurable, ed: Measurable): MeasuredResult;
  avci_karagoz_2009(re: number, ed: number): number;
  avci_karagoz_2009(re: Measurable, ed: Measurable): MeasuredResult;
  papaevangelo_2010(re: number, ed: number): number;
  papaevangelo_2010(re: Measurable, ed: Measurable): MeasuredResult;
  brkic_2011_1(re: number, ed: number): number;
  brkic_2011_1(re: Measurable, ed: Measurable): MeasuredResult;
  brkic_2011_2(re: number, ed: number): number;
  brkic_2011_2(re: Measurable, ed: Measurable): MeasuredResult;
  fang_2011(re: number, ed: number): number;
  fang_2011(re: Measurable, ed: Measurable): MeasuredResult;
  friction_factor(re: number, ed: number): number;
  friction_factor(re: Measurable, ed: Measurable): MeasuredResult;
  friction_factor_with(method: MethodName | number, re: number, ed: number): number;
  friction_factor_with(method: MethodName | number, re: Measurable, ed: Measurable): MeasuredResult;
  darcy_weisbach(fd: number, l: number, d: number, rho: number, v: number): number;
  darcy_weisbach(fd: Measurable, l: Measurable, d: Measurable, rho: Measurable, v: Measurable): MeasuredResult;
  one_phase_dp(m: number, rho: number, mu: number, d: number, roughness: number, l: number): number;
  one_phase_dp(m: Measurable, rho: Measurable, mu: Measurable, d: Measurable, roughness: Measurable, l: Measurable): MeasuredResult;
  pipe_pressure_drop(input: PipePressureDropInput): PipePressureDrop;
  rectangular_laminar_product(aspect_ratio: number): number;
  rectangular_laminar_product(aspect_ratio: Measurable): MeasuredResult;
  annular_laminar_product(radius_ratio: number): number;
  annular_laminar_product(radius_ratio: Measurable): MeasuredResult;
  rectangular_hydraulic_diameter(width: number, height: number): number;
  rectangular_hydraulic_diameter(width: Measurable, height: Measurable): MeasuredResult;
  annular_hydraulic_diameter(inner_radius: number, outer_radius: number): number;
  annular_hydraulic_diameter(inner_radius: Measurable, outer_radius: Measurable): MeasuredResult;
}

export interface FluidFriction {
  version: string;
  exports: WebAssembly.Exports;
  f64: Functions & NumberForms;
  f32: Functions;
}
