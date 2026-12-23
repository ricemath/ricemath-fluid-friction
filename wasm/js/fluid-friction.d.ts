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

export interface Functions {
  laminar(re: number): number;
  colebrook(re: number, ed: number): number;
  clamond(re: number, ed: number): number;
  blasius(re: number): number;
  prandtl_von_karman_nikuradse(re: number): number;
  von_karman(ed: number): number;
  moody(re: number, ed: number): number;
  alshul_1952(re: number, ed: number): number;
  wood_1966(re: number, ed: number): number;
  churchill_1973(re: number, ed: number): number;
  eck_1973(re: number, ed: number): number;
  jain_1976(re: number, ed: number): number;
  swamee_jain_1976(re: number, ed: number): number;
  churchill_1977(re: number, ed: number): number;
  chen_1979(re: number, ed: number): number;
  round_1980(re: number, ed: number): number;
  shacham_1980(re: number, ed: number): number;
  barr_1981(re: number, ed: number): number;
  zigrang_sylvester_1(re: number, ed: number): number;
  zigrang_sylvester_2(re: number, ed: number): number;
  haaland(re: number, ed: number): number;
  serghides_1(re: number, ed: number): number;
  serghides_2(re: number, ed: number): number;
  tsal_1989(re: number, ed: number): number;
  manadilli_1997(re: number, ed: number): number;
  romeo_2002(re: number, ed: number): number;
  sonnad_goudar_2006(re: number, ed: number): number;
  rao_kumar_2007(re: number, ed: number): number;
  buzzelli_2008(re: number, ed: number): number;
  avci_karagoz_2009(re: number, ed: number): number;
  papaevangelo_2010(re: number, ed: number): number;
  brkic_2011_1(re: number, ed: number): number;
  brkic_2011_2(re: number, ed: number): number;
  fang_2011(re: number, ed: number): number;
  friction_factor(re: number, ed: number): number;
  friction_factor_with(method: MethodName | number, re: number, ed: number): number;
  darcy_weisbach(fd: number, l: number, d: number, rho: number, v: number): number;
  one_phase_dp(m: number, rho: number, mu: number, d: number, roughness: number, l: number): number;
  rectangular_laminar_product(aspect_ratio: number): number;
  annular_laminar_product(radius_ratio: number): number;
  rectangular_hydraulic_diameter(width: number, height: number): number;
  annular_hydraulic_diameter(inner_radius: number, outer_radius: number): number;
}

export interface FluidFriction {
  version: string;
  exports: WebAssembly.Exports;
  f64: Functions;
  f32: Functions;
}
