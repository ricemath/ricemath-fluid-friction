import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
export const artifacts = [
  "excel/src/register.js",
  "excel/src/functions.js",
  "excel/src/engine.js",
  "excel/src/functions.html",
  "excel/src/functions.json",
  "excel/src/ricemath_fluid_friction_wasm.wasm",
  "wasm/js/fluid-friction.js",
  "wasm/js/number-forms.js",
];
export function checkManifest(file, dist) {
  const xml = readFileSync(file, "utf8");
  const stack = [];
  let roots = 0;
  const clean = xml.replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/g, "");
  const tokens = clean.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== clean) throw new Error("Malformed XML tag");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) throw new Error("Text outside root tag");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)(?:\s+[\w:.-]+\s*=\s*(?:"[^"<>]*"|'[^'<>]*'))*\s*(\/?)>$/.exec(
      token,
    );
    if (!tag) throw new Error("Malformed XML tag");
    if (tag[1]) {
      if (tag[3] || stack.pop() !== tag[2]) throw new Error("Unbalanced XML tag");
    } else {
      if (!stack.length) roots++;
      if (!tag[3]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) throw new Error("Expected one balanced root tag");
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    throw new Error("Invalid Id GUID");
  const pkg = JSON.parse(readFileSync(path.join(path.dirname(file), "package.json"), "utf8"));
  if (!xml.includes(`<Version>${pkg.version}.0</Version>`))
    throw new Error("Invalid manifest version");
  const namespace = /<Namespace resid="([^"]+)"\s*\/>/.exec(xml)?.[1];
  if (!namespace || !xml.includes(`id="${namespace}" DefaultValue="FLUIDFRICTION"`))
    throw new Error("Invalid namespace");
  const resources = [...xml.matchAll(/<(?:bt:Url|SourceLocation)\b[^>]*DefaultValue="([^"]+)"/g)];
  if (!resources.length) throw new Error("Missing resource URLs");
  for (const [, value] of resources) {
    const url = new URL(value);
    const relative = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !artifacts.includes(relative) ||
      (dist && !existsSync(path.join(dist, relative)))
    )
      throw new Error(`Missing resource: ${value}`);
  }
  for (const [, id] of xml.matchAll(/\bresid="([^"]+)"/g)) {
    if (!xml.includes(`id="${id}"`)) throw new Error(`Missing resource id: ${id}`);
  }
}
if (import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  checkManifest(path.resolve(process.argv[2] ?? "excel/manifest.xml"), process.argv[3]);
}
