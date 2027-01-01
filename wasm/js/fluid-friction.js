import { NUMBER_FORMS } from "./number-forms.js";
/** @typedef {Object} PipePressureDropInput
 * @property {number} volume_flow m^3/s
 * @property {number} density kg/m^3
 * @property {number} viscosity Pa s (dynamic)
 * @property {number} diameter m
 * @property {number} roughness m (absolute)
 * @property {number} length m
 * @property {number} gravity m/s^2
 */
/** @typedef {Object} PipePressureDrop
 * @property {number} velocity m/s
 * @property {number} reynolds
 * @property {number} relative_roughness
 * @property {"laminar" | "turbulent"} regime
 * @property {number} friction_factor
 * @property {number} pressure_drop Pa
 * @property {number} head_loss m
 * @property {number} pressure_gradient Pa/m
 * @property {number} pumping_power W
 */
/** @typedef {Object} Functions
 * @property {(re: number) => number} laminar
 * @property {(re: number, ed: number) => number} colebrook
 * @property {(re: number, ed: number) => number} clamond
 * @property {(re: number) => number} blasius
 * @property {(re: number) => number} prandtl_von_karman_nikuradse
 * @property {(ed: number) => number} von_karman
 * @property {(re: number, ed: number) => number} moody
 * @property {(re: number, ed: number) => number} alshul_1952
 * @property {(re: number, ed: number) => number} wood_1966
 * @property {(re: number, ed: number) => number} churchill_1973
 * @property {(re: number, ed: number) => number} eck_1973
 * @property {(re: number, ed: number) => number} jain_1976
 * @property {(re: number, ed: number) => number} swamee_jain_1976
 * @property {(re: number, ed: number) => number} churchill_1977
 * @property {(re: number, ed: number) => number} chen_1979
 * @property {(re: number, ed: number) => number} round_1980
 * @property {(re: number, ed: number) => number} shacham_1980
 * @property {(re: number, ed: number) => number} barr_1981
 * @property {(re: number, ed: number) => number} zigrang_sylvester_1
 * @property {(re: number, ed: number) => number} zigrang_sylvester_2
 * @property {(re: number, ed: number) => number} haaland
 * @property {(re: number, ed: number) => number} serghides_1
 * @property {(re: number, ed: number) => number} serghides_2
 * @property {(re: number, ed: number) => number} tsal_1989
 * @property {(re: number, ed: number) => number} manadilli_1997
 * @property {(re: number, ed: number) => number} romeo_2002
 * @property {(re: number, ed: number) => number} sonnad_goudar_2006
 * @property {(re: number, ed: number) => number} rao_kumar_2007
 * @property {(re: number, ed: number) => number} buzzelli_2008
 * @property {(re: number, ed: number) => number} avci_karagoz_2009
 * @property {(re: number, ed: number) => number} papaevangelo_2010
 * @property {(re: number, ed: number) => number} brkic_2011_1
 * @property {(re: number, ed: number) => number} brkic_2011_2
 * @property {(re: number, ed: number) => number} fang_2011
 * @property {(re: number, ed: number) => number} friction_factor
 * @property {(method: string | number, re: number, ed: number) => number} friction_factor_with
 * @property {(fd: number, l: number, d: number, rho: number, v: number) => number} darcy_weisbach
 * @property {(m: number, rho: number, mu: number, d: number, roughness: number, l: number) => number} one_phase_dp
 * @property {(args: PipePressureDropInput) => PipePressureDrop} pipe_pressure_drop
 * @property {(aspect_ratio: number) => number} rectangular_laminar_product
 * @property {(radius_ratio: number) => number} annular_laminar_product
 * @property {(width: number, height: number) => number} rectangular_hydraulic_diameter
 * @property {(inner_radius: number, outer_radius: number) => number} annular_hydraulic_diameter
 */
/** Internal ABI: numeric functions and the shared linear memory.
 * @typedef {WebAssembly.Exports & {memory: WebAssembly.Memory} &
 *   Record<`rm_friction_wasm_${string}`, (...args: number[]) => number>} WasmExports
 */
/** @typedef {Object} FluidFriction
 * @property {string} version
 * @property {WebAssembly.Exports} exports
 * @property {Functions & import("./number-forms.js").NumberForms} f64
 * @property {Functions} f32
 */

/** Status kinds; input positions occupy the higher bytes. @type {Readonly<Object<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, UNKNOWN_METHOD: 6,
});

/** Stable method names, indexed by method number. @type {readonly string[]} */
export const METHODS = Object.freeze([
  "laminar", "colebrook", "clamond", "blasius",
  "prandtl_von_karman_nikuradse", "von_karman", "moody", "alshul_1952",
  "wood_1966", "churchill_1973", "eck_1973", "jain_1976", "swamee_jain_1976",
  "churchill_1977", "chen_1979", "round_1980", "shacham_1980", "barr_1981",
  "zigrang_sylvester_1", "zigrang_sylvester_2", "haaland", "serghides_1",
  "serghides_2", "tsal_1989", "manadilli_1997", "romeo_2002",
  "sonnad_goudar_2006", "rao_kumar_2007", "buzzelli_2008", "avci_karagoz_2009",
  "papaevangelo_2010", "brkic_2011_1", "brkic_2011_2", "fang_2011",
]);

/** Reynolds number below which the dispatcher selects laminar flow. @type {number} */
export const LAMINAR_TRANSITION_PIPE = 2040;

/** An unsuccessful calculation, preserving the module's complete status. */
export class FrictionError extends Error {
  /** @type {string} @override */
  name = "FrictionError";

  /** @param {number} status Full status, including input position.
   * @param {string} code Module status name.
   * @param {string | null} input Invalid input name, if supplied.
   */
  constructor(status, code, input) {
    super(`${code}${input === null ? "" : ` ${input}`} (status ${status})`);
    /** @type {number} */
    this.status = status;
    /** @type {string} */
    this.code = code;
    /** @type {string | null} */
    this.input = input;
    /** Reason text of the module, such as `std_dev`, when it gives one. @type {string | null} */
    this.detail = null;
  }
}

/** Operation numbers and input names of the functions that accept measured inputs.
 * @type {Readonly<Record<string, {op: number, inputs: readonly string[]}>>} */
const MEASURED = (() => {
  /** @type {Record<string, {op: number, inputs: readonly string[]}>} */
  const table = {};
  METHODS.forEach((name, op) => {
    table[name] = { op, inputs: name === "von_karman" ? ["ed"] :
      ["laminar", "blasius", "prandtl_von_karman_nikuradse"].includes(name) ? ["re"] : ["re", "ed"] };
  });
  table.friction_factor = { op: 34, inputs: ["re", "ed"] };
  table.darcy_weisbach = { op: 35, inputs: ["fd", "l", "d", "rho", "v"] };
  table.one_phase_dp = { op: 36, inputs: ["m", "rho", "mu", "d", "roughness", "l"] };
  table.rectangular_hydraulic_diameter = { op: 37, inputs: ["width", "height"] };
  table.annular_hydraulic_diameter = { op: 38, inputs: ["inner_radius", "outer_radius"] };
  table.friction_factor_with = { op: 39, inputs: ["re", "ed"] };
  table.rectangular_laminar_product = { op: 40, inputs: ["aspect_ratio"] };
  table.annular_laminar_product = { op: 41, inputs: ["radius_ratio"] };
  return Object.freeze(table);
})();

/** Warning from a propagated call. @typedef {{kind: "near_limit", input: string | null}} Warning */
/** Result of a call with measured inputs.
 * @typedef {{value: number, stdDev: number, gradient: number[], warnings: Warning[]}} MeasuredResult
 */

/** Split a measured argument into value and deviation. Numbers are exact.
 * @param {unknown} arg
 * @param {string} name
 * @returns {[number, number]}
 */
function splitMeasured(arg, name) {
  if (typeof arg === "number") return [arg, 0];
  if (arg !== null && typeof arg === "object") {
    const keys = Object.keys(arg);
    const record = /** @type {{value?: unknown, stdDev?: unknown}} */ (arg);
    if (keys.length === 2 && keys.includes("value") && keys.includes("stdDev") &&
        typeof record.value === "number" && typeof record.stdDev === "number") {
      return [record.value, record.stdDev];
    }
    if (arg.constructor?.name === "Uncertain" || keys.some((k) => k !== "value" && k !== "stdDev")) {
      throw new TypeError(`${name}: a RiceMath Uncertain object loses its correlations here; ` +
        "pass { value, stdDev } records, which are treated as independent");
    }
  }
  throw new TypeError(`${name}: expected a number or a { value, stdDev } record`);
}

/** Add the measured-input path to the functions of one precision.
 * @param {Functions} functions
 * @param {64 | 32} precision
 * @param {Float64ArrayConstructor | Float32ArrayConstructor} ArrayType
 * @param {WasmExports} exports
 * @param {(address: number) => string} text
 */
function addMeasured(functions, precision, ArrayType, exports, text) {
  const table = /** @type {Record<string, (...args: unknown[]) => unknown>} */ (
    /** @type {unknown} */ (functions));
  const address = exports.rm_friction_wasm_propagate_ptr(precision);
  for (const [name, { op, inputs }] of Object.entries(MEASURED)) {
    const plain = table[name];
    const withMethod = name === "friction_factor_with";
    table[name] = (...args) => {
      // The numeric path comes first; only an object argument selects the measured path.
      const start = withMethod ? 1 : 0;
      let measured = false;
      for (let i = start; i < args.length; i++) {
        if (typeof args[i] === "object" && args[i] !== null) { measured = true; break; }
      }
      if (!measured) return plain(...args);
      let method = 0;
      if (withMethod) {
        const first = args[0];
        method = typeof first === "string" ? METHODS.indexOf(first) : /** @type {number} */ (first);
        if (!Number.isInteger(method) || method < 0 || method >= METHODS.length) {
          throw new FrictionError(STATUS.UNKNOWN_METHOD, "unknown_method", "method");
        }
        args = args.slice(1);
      }
      if (args.length !== inputs.length) throw new TypeError(`${name}: expected ${inputs.length} arguments`);
      const view = new ArrayType(exports.memory.buffer, address, 15 + 6);
      inputs.forEach((input, i) => {
        const [value, stdDev] = splitMeasured(args[i], input);
        view[i] = value;
        view[6 + i] = stdDev;
      });
      const status = exports.rm_friction_wasm_propagate(precision, op, method);
      if (status !== STATUS.OK) {
        const kind = status & 255;
        const code = ["bad_std_dev", "bad_correlation", "unavailable"][kind - 7] ??
          text(exports.rm_friction_wasm_status_name(status));
        const detail = exports.rm_friction_wasm_propagate_detail(precision);
        const input = status >= 256 ? (inputs[(status >> 8) - 1] ?? null) : null;
        const error = new FrictionError(status, code, input);
        error.detail = detail === 0 ? null : text(detail);
        throw error;
      }
      const out = new ArrayType(exports.memory.buffer, address, 21);
      const note = exports.rm_friction_wasm_propagate_note(precision);
      /** @type {Warning[]} */
      const warnings = [];
      if ((note & 255) === 1) {
        const input = note >= 256 ? (inputs[(note >> 8) - 1] ?? null) : null;
        warnings.push({ kind: "near_limit", input });
        console.warn(`near_limit${input === null ? "" : ` ${input}`}`);
      }
      return { value: out[12], stdDev: out[13], gradient: Array.from(out.subarray(14, 14 + inputs.length)), warnings };
    };
  }
}


/** Input error of a number form; the input position is in the higher bytes, as in the module.
 * @param {number} index
 * @param {string} name
 */
const invalid = (index, name) =>
  new FrictionError(((index + 1) << 8) | STATUS.INVALID_INPUT, "invalid_input", name);

const INT64_MIN = -(2n ** 63n);
const INT64_MAX = 2n ** 63n - 1n;
/** @param {bigint} x */
const bitLength = (x) => x.toString(2).length;

/** The `f64` that is nearest to num/den (ties to even), with one rounding.
 * @param {bigint} num
 * @param {bigint} den Not 0.
 * @returns {number}
 */
function nearest(num, den) {
  if (num === 0n) return 0;
  const negative = (num < 0n) !== (den < 0n);
  const a = num < 0n ? -num : num;
  const b = den < 0n ? -den : den;
  // q = floor(a * 2^shift / b) has 55 or 56 bits; the rest is a sticky bit.
  const shift = 55 + bitLength(b) - bitLength(a);
  const top = shift >= 0 ? a << BigInt(shift) : a;
  const bottom = shift >= 0 ? b : b << BigInt(-shift);
  let q = top / bottom;
  const sticky = top % bottom !== 0n;
  const drop = BigInt(bitLength(q) - 53);
  const low = q & ((1n << drop) - 1n);
  const half = 1n << (drop - 1n);
  q >>= drop;
  if (low > half || (low === half && (sticky || (q & 1n) === 1n))) q += 1n;
  const value = Number(q) * 2 ** (Number(drop) - shift);
  return negative ? -value : value;
}

/** An integer that `f64` holds exactly, as in the Rust forms. Others are an error.
 * @param {unknown} x
 * @param {number} index
 * @param {string} name
 * @returns {number}
 */
function wholeNumber(x, index, name) {
  if (typeof x !== "bigint") throw new TypeError(`${name}: expected a bigint`);
  if (x < INT64_MIN || x > INT64_MAX) throw invalid(index, name);
  const size = x < 0n ? -x : x;
  if (size === 0n) return 0;
  let zeros = 0;
  while (((size >> BigInt(zeros)) & 1n) === 0n) zeros++;
  if (bitLength(size) > 53 + zeros) throw invalid(index, name);
  return Number(x);
}

/** A `bigint` or a `{ num, den }` ratio with `bigint` parts, rounded one time to `f64`.
 * @param {unknown} x
 * @param {number} index
 * @param {string} name
 * @returns {number}
 */
function exactNumber(x, index, name) {
  if (typeof x === "bigint") return wholeNumber(x, index, name);
  const part = /** @type {{num?: unknown, den?: unknown} | null} */ (x);
  if (part === null || typeof part !== "object" ||
      typeof part.num !== "bigint" || typeof part.den !== "bigint") {
    throw new TypeError(`${name}: expected a bigint or a { num, den } ratio of bigint`);
  }
  const { num, den } = part;
  if (num < INT64_MIN || num > INT64_MAX || den < INT64_MIN || den > INT64_MAX || den === 0n) {
    throw invalid(index, name);
  }
  return nearest(num, den);
}

/** A number, rounded to single precision.
 * @param {unknown} x
 * @param {number} index
 * @param {string} name
 * @returns {number}
 */
function singleNumber(x, index, name) {
  if (typeof x !== "number") throw new TypeError(`${name}: expected a number`);
  return Math.fround(x);
}

/** Add the `_f32`, `_ratio` and `_i64` forms (the table is generated) to the `f64` functions.
 * @param {Functions} f64
 * @param {Functions} f32
 */
function addNumberForms(f64, f32) {
  const plain = /** @type {Record<string, (...args: unknown[]) => unknown>} */ (
    /** @type {unknown} */ (f64));
  const single = /** @type {Record<string, (...args: unknown[]) => unknown>} */ (
    /** @type {unknown} */ (f32));
  /** @type {Record<string, unknown>} */
  const target = /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (f64));
  /** @type {Record<string, (x: unknown, index: number, name: string) => number>} */
  const forms = { f32: singleNumber, ratio: exactNumber, i64: wholeNumber };
  for (const [name, inputs, record] of NUMBER_FORMS) {
    for (const [suffix, convert] of Object.entries(forms)) {
      const call = suffix === "f32" ? single[name] : plain[name];
      target[`${name}_${suffix}`] = (/** @type {unknown[]} */ ...args) => {
        const given = record ? inputs.map((n) => /** @type {Record<string, unknown>} */ (args[0])[n]) : args;
        if ((record && (args.length !== 1 || typeof args[0] !== "object" || args[0] === null)) ||
            (!record && args.length !== inputs.length)) {
          throw new TypeError(`${name}_${suffix}: expected ${record ? "one record" : `${inputs.length} arguments`}`);
        }
        const values = inputs.map((n, i) => (n === "method" ? given[i] : convert(given[i], i, n)));
        if (!record) return call(...values);
        return call(Object.fromEntries(inputs.map((n, i) => [n, values[i]])));
      };
    }
  }
}

/** File name of the module that the npm package ships next to this file. */
export const WASM_FILE = "ricemath_fluid_friction_wasm.wasm";

/** Read the packaged module: from the file system for a file: URL (Node), else with fetch.
 * @returns {Promise<ArrayBuffer | Uint8Array>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables: the wrapper keeps no dependency on Node type declarations.
    const fsName = "node:fs/promises", urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate caller-supplied bytes or a compiled module, with no imports. With no
 * argument, load the module packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source] Module bytes or compiled module.
 * @returns {Promise<FluidFriction>} Independent instance and both numeric APIs.
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  // The runtime overload returns an Instance for a Module, or a result for bytes.
  const result = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(source, {}));
  const instance = result instanceof WebAssembly.Instance ? result : result.instance;
  const exports = /** @type {WasmExports} */ (instance.exports);
  const decoder = new TextDecoder();
  /** @param {number} address */
  const text = (address) => {
    const bytes = new Uint8Array(exports.memory.buffer);
    let end = address;
    while (end < bytes.length && bytes[end] !== 0) end++;
    return decoder.decode(bytes.subarray(address, end));
  };
  if (exports.rm_friction_wasm_method_count() !== METHODS.length ||
      METHODS.some((name, n) => text(exports.rm_friction_wasm_method_name(n)) !== name) ||
      exports.rm_friction_wasm_laminar_transition_pipe() !== LAMINAR_TRANSITION_PIPE) {
    throw new Error("module and wrapper do not match");
  }

  /** @param {"" | "_f32"} suffix
   * @param {Float64ArrayConstructor | Float32ArrayConstructor} ArrayType
   * @returns {Functions}
   */
  const makeFunctions = (suffix, ArrayType) => {
    const pointer = exports[`rm_friction_wasm_out_ptr${suffix}`]();
    let view = new ArrayType(exports.memory.buffer, pointer, 1);
    /** @param {string} operation
     * @param {readonly string[]} inputs
     * @param {readonly number[]} args
     * @returns {number}
     */
    const call = (operation, inputs, args) => {
      const status = exports[`rm_friction_wasm_${operation}${suffix}`](...args);
      if (status !== STATUS.OK) {
        const input = status >= 256 ? (inputs[(status >> 8) - 1] ?? null) : null;
        throw new FrictionError(status, text(exports.rm_friction_wasm_status_name(status)), input);
      }
      if (view.byteLength === 0) view = new ArrayType(exports.memory.buffer, pointer, 1);
      return view[0];
    };
    // The method loop and assignments below fill every Functions member before return.
    const functions = /** @type {Functions & Record<string, (...args: number[]) => number>} */ ({});
    METHODS.forEach((name, method) => {
      if (name === "von_karman") {
        functions[name] = (ed) => call("direct", ["ed"], [method, 0, ed]);
      } else if (["laminar", "blasius", "prandtl_von_karman_nikuradse"].includes(name)) {
        functions[name] = (re) => call("direct", ["re"], [method, re, 0]);
      } else {
        functions[name] = (re, ed) => call("direct", ["re", "ed"], [method, re, ed]);
      }
    });
    functions.friction_factor = (re, ed) => call("friction_factor", ["re", "ed"], [re, ed]);
    functions.friction_factor_with = (method, re, ed) => {
      const number = typeof method === "string" ? METHODS.indexOf(method) : method;
      if (!Number.isInteger(number) || number < 0 || number >= METHODS.length) {
        throw new FrictionError(STATUS.UNKNOWN_METHOD, "unknown_method", "method");
      }
      return call("friction_factor_with", ["method", "re", "ed"], [number, re, ed]);
    };
    functions.darcy_weisbach = (fd, l, d, rho, v) =>
      call("darcy_weisbach", ["fd", "l", "d", "rho", "v"], [fd, l, d, rho, v]);
    functions.one_phase_dp = (m, rho, mu, d, roughness, l) =>
      call("one_phase_dp", ["m", "rho", "mu", "d", "roughness", "l"], [m, rho, mu, d, roughness, l]);
    const recordPointer = exports[`rm_friction_wasm_record_ptr${suffix}`]();
    const pipeNames = ["volume_flow", "density", "viscosity", "diameter", "roughness", "length", "gravity"];
    functions.pipe_pressure_drop = (args) => {
      const values = pipeNames.map((name) => /** @type {Record<string, number>} */ (args)[name]);
      const status = exports[`rm_friction_wasm_pipe_pressure_drop${suffix}`](...values);
      if (status !== STATUS.OK) {
        const input = status >= 256 ? (pipeNames[(status >> 8) - 1] ?? null) : null;
        throw new FrictionError(status, text(exports.rm_friction_wasm_status_name(status)), input);
      }
      const record = new ArrayType(exports.memory.buffer, recordPointer, 8);
      const regime = new Int32Array(exports.memory.buffer, recordPointer + 8 * ArrayType.BYTES_PER_ELEMENT, 1)[0];
      return {
        velocity: record[0], reynolds: record[1], relative_roughness: record[2],
        regime: regime === 0 ? "laminar" : "turbulent",
        friction_factor: record[3], pressure_drop: record[4], head_loss: record[5],
        pressure_gradient: record[6], pumping_power: record[7],
      };
    };
    functions.rectangular_laminar_product = (aspect_ratio) =>
      call("rectangular_laminar_product", ["aspect_ratio"], [aspect_ratio]);
    functions.annular_laminar_product = (radius_ratio) =>
      call("annular_laminar_product", ["radius_ratio"], [radius_ratio]);
    functions.rectangular_hydraulic_diameter = (width, height) =>
      call("rectangular_hydraulic_diameter", ["width", "height"], [width, height]);
    functions.annular_hydraulic_diameter = (inner_radius, outer_radius) =>
      call("annular_hydraulic_diameter", ["inner_radius", "outer_radius"], [inner_radius, outer_radius]);
    addMeasured(functions, suffix === "" ? 64 : 32, ArrayType, exports, text);
    return functions;
  };
  const f64 = makeFunctions("", Float64Array);
  const f32 = makeFunctions("_f32", Float32Array);
  addNumberForms(f64, f32);
  return {
    version: text(exports.rm_friction_wasm_version()), exports,
    f64: /** @type {FluidFriction["f64"]} */ (f64), f32,
  };
}
