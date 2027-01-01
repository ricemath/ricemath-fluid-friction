import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";

// The Go port uses its standard-library math; it meets O/X bounds rather than promising Rust bits.
test("fresh Go scalar O/X and uncertainty derivatives", { timeout: 55000 }, () => {
  const output = execFileSync("nice", ["-n", "10", "go", "test", "-p", "2", "-run", "^TestSverifFresh$", "-count=1", "."], {
    cwd: new URL("../go/", import.meta.url), encoding: "utf8", timeout: 50000,
  });
  assert.match(output, /^ok\s/m);
});
