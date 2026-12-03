import { readFileSync } from "node:fs";

export interface Line {
  no: number;
  kind: string;
  name: string;
  args: number[];
  status: number;
  bits: string;
}

const view = new DataView(new ArrayBuffer(8));

export function fromBits(hex: string): number {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
export function toBits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

/** Reads the f64 F, W, P and Q lines of the native results file. */
export function readResults(path: string): Line[] {
  const lines: Line[] = [];
  readFileSync(path, "utf8")
    .split("\n")
    .forEach((text, index): void => {
      const f = text.split("\t");
      const kind = f[0] ?? "";
      if (f[1] !== "f64" || !["F", "W", "P", "Q"].includes(kind)) return;
      const first = kind === "F" || kind === "W" ? 3 : 2;
      const name = kind === "P" ? "one_phase_dp" : kind === "Q" ? "darcy_weisbach" : (f[2] ?? "");
      lines.push({
        no: index + 1,
        kind,
        name,
        args: f
          .slice(first, -2)
          .filter((s) => s !== "-")
          .map(fromBits),
        status: Number(f.at(-2)),
        bits: f.at(-1) ?? "",
      });
    });
  return lines;
}

/** Reads a fixture file: `#` lines skipped, the header dropped, tab fields; `-` stays text. */
export function readFixture(path: URL): { no: number; f: string[] }[] {
  return readFileSync(path, "utf8")
    .split("\n")
    .map((text, index) => ({ no: index + 1, f: text.split("\t") }))
    .filter(({ f }) => f.length > 1 && !(f[0] ?? "").startsWith("#"))
    .slice(1);
}
