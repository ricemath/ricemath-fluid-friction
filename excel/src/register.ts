import * as f from "./functions.ts";
import { setEngine, setErrorFactory } from "./engine.ts";
import { load } from "../../wasm/js/fluid-friction.js";
declare const Office: {
  onReady(callback: () => void): Promise<unknown>;
};
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => number): void;
  ErrorCode: {
    readonly invalidNumber: "#NUM!";
    readonly notAvailable: "#N/A";
    readonly invalidValue: "#VALUE!";
  };
  Error: new (code: string, message?: string) => Error;
};
const functions = {
  FRICTION_FACTOR: f.frictionFactor,
  FRICTION_FACTOR_WITH: f.frictionFactorWith,
  DARCY_WEISBACH: f.darcyWeisbach,
  ONE_PHASE_DP: f.onePhaseDp,
  LAMINAR: f.laminar,
  COLEBROOK: f.colebrook,
  CLAMOND: f.clamond,
  BLASIUS: f.blasius,
  PRANDTL_VON_KARMAN_NIKURADSE: f.prandtlVonKarmanNikuradse,
  VON_KARMAN: f.vonKarman,
  MOODY: f.moody,
  ALSHUL_1952: f.alshul1952,
  WOOD_1966: f.wood1966,
  CHURCHILL_1973: f.churchill1973,
  ECK_1973: f.eck1973,
  JAIN_1976: f.jain1976,
  SWAMEE_JAIN_1976: f.swameeJain1976,
  CHURCHILL_1977: f.churchill1977,
  CHEN_1979: f.chen1979,
  ROUND_1980: f.round1980,
  SHACHAM_1980: f.shacham1980,
  BARR_1981: f.barr1981,
  ZIGRANG_SYLVESTER_1: f.zigrangSylvester1,
  ZIGRANG_SYLVESTER_2: f.zigrangSylvester2,
  HAALAND: f.haaland,
  SERGHIDES_1: f.serghides1,
  SERGHIDES_2: f.serghides2,
  TSAL_1989: f.tsal1989,
  MANADILLI_1997: f.manadilli1997,
  ROMEO_2002: f.romeo2002,
  SONNAD_GOUDAR_2006: f.sonnadGoudar2006,
  RAO_KUMAR_2007: f.raoKumar2007,
  BUZZELLI_2008: f.buzzelli2008,
  AVCI_KARAGOZ_2009: f.avciKaragoz2009,
  PAPAEVANGELO_2010: f.papaevangelo2010,
  BRKIC_2011_1: f.brkic20111,
  BRKIC_2011_2: f.brkic20112,
  FANG_2011: f.fang2011,
};
void Office.onReady(() => {
  void initialize();
});
async function initialize(): Promise<void> {
  const response = await fetch(new URL("ricemath_fluid_friction_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(functions)) CustomFunctions.associate(id, fn);
}
