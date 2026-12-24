import { FrictionError } from "../../wasm/js/fluid-friction.js";
import type { FluidFriction } from "../../wasm/js/fluid-friction.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
export class ExcelFunctionError extends Error {
  readonly code: ExcelErrorCode;
  constructor(code: ExcelErrorCode, message: string) {
    super(message);
    this.name = "ExcelFunctionError";
    this.code = code;
  }
}
let loaded: FluidFriction | undefined;
let errorFactory = (code: ExcelErrorCode, message: string): Error =>
  new ExcelFunctionError(code, message);

export function setEngine(ff: FluidFriction): void {
  loaded = ff;
}
export function engine(): FluidFriction {
  if (!loaded) throw new Error("engine not loaded");
  return loaded;
}
export function setErrorFactory(factory: (code: ExcelErrorCode, message: string) => Error): void {
  errorFactory = factory;
}
/** One result row of a _U function: value, std_dev, note. */
export type UncertainRow = (number | string | Error)[][];
type MeasuredCall = (...args: unknown[]) => {
  value: number;
  stdDev: number;
  warnings: { input: string | null }[];
};

/** An empty or missing standard deviation cell is 0; text that is no number is refused. */
function deviation(cell: unknown): number {
  if (cell === undefined || cell === null || cell === "") return 0;
  return typeof cell === "number" ? cell : Number.NaN;
}

/**
 * Calls the measured form of one function. `lead` holds arguments before the inputs (a method name).
 * An unavailable output gives #N/A in the first two cells and the reason in the note cell.
 */
export function callU(
  name: string,
  values: number[],
  sds: unknown[],
  lead: string[] = [],
): UncertainRow {
  const inputs = values.map((value, i) => ({ value, stdDev: deviation(sds[i]) }));
  const table = engine().f64 as unknown as Record<string, MeasuredCall | undefined>;
  const fn = table[name];
  if (!fn) throw new Error(`no measured form ${name}`);
  try {
    const result = fn(...lead, ...inputs);
    const warning = result.warnings[0];
    const note = warning ? `near_limit${warning.input === null ? "" : ` ${warning.input}`}` : "";
    return [[result.value, result.stdDev, note]];
  } catch (error) {
    if (!(error instanceof FrictionError)) throw error;
    const kind = error.status & 255;
    if (kind === 9) {
      const reason = error.detail ?? error.code;
      return [[errorFactory("#N/A", reason), errorFactory("#N/A", reason), reason]];
    }
    // The plain messages stay the same; a refused standard deviation names std_dev.
    const text =
      kind === 1
        ? `invalid input ${error.input ?? "unknown"}`
        : kind === 2
          ? "no value"
          : [error.code, error.input, error.detail].filter(Boolean).join(" ");
    throw errorFactory(kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!", text);
  }
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof FrictionError)) throw error;
    const kind = error.status & 255;
    const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
    const message =
      kind === 1
        ? `invalid input ${error.input ?? "unknown"}`
        : kind === 2
          ? "no value"
          : error.code;
    throw errorFactory(code, message);
  }
}
