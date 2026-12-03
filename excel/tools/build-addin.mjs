import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { artifacts, checkManifest } from "./check-manifest.mjs";
const root = path.resolve(import.meta.dirname, "../..");
const out = path.resolve(process.argv[2] ?? "target/excel/dist");
const target = path.join(out, "excel/src");
mkdirSync(target, { recursive: true });
const result = spawnSync(
  "tsc",
  ["-p", "excel/tsconfig.json", "--noEmit", "false", "--rootDir", "excel/src", "--outDir", target],
  { cwd: root, stdio: "inherit" },
);
if (result.error) throw result.error;
if (result.status !== 0) throw new Error("TypeScript build failed");
writeFileSync(
  path.join(target, "functions.html"),
  `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <title>Fluid friction custom functions</title>
    <script src="https://officeapis.public.onecdn.static.microsoft/1/office.js"></script>
    <script type="module" src="./register.js"></script>
  </head>
  <body></body>
</html>
`,
);
for (const file of artifacts) {
  if (file.endsWith(".html") || (file.endsWith(".js") && !file.startsWith("wasm/"))) continue;
  const source = file.endsWith(".wasm")
    ? (process.env.RICEMATH_FF_WASM ?? "target/wasm/ricemath_fluid_friction_wasm.wasm")
    : file.endsWith("functions.json")
      ? "excel/generated/functions.json"
      : file;
  mkdirSync(path.dirname(path.join(out, file)), { recursive: true });
  copyFileSync(path.resolve(root, source), path.join(out, file));
}
copyFileSync(path.join(root, "excel/manifest.xml"), path.join(out, "manifest.xml"));
copyFileSync(path.join(root, "excel/package.json"), path.join(out, "package.json"));
checkManifest(path.join(root, "excel/manifest.xml"), out);
for (const file of artifacts) readFileSync(path.join(out, file));
