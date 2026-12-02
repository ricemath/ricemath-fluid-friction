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
