import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
const args = process.argv.slice(2);
const check = args.includes("--check");
const root = path.resolve(
  args.find((arg) => arg !== "--check") ?? path.join(import.meta.dirname, "../.."),
);
const source = readFileSync(path.join(root, "excel/src/functions.ts"), "utf8");
const functions = [];
for (const match of source.matchAll(/\/\*\*([\s\S]*?)\*\//g)) {
  const lines = match[1].split("\n").map((line) => line.replace(/^\s*\* ?/, "").trim());
  const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
  if (!id) continue;
  const description = lines
    .slice(
      0,
      lines.findIndex((line) => line.startsWith("@")),
    )
    .filter(Boolean)
    .join(" ");
  if (!description) throw new Error(`${id}: missing description`);
  if (functions.some((fn) => fn.id === id)) throw new Error(`${id}: duplicate id`);
  const parameters = lines
    .filter((line) => line.startsWith("@param"))
    .map((line) => {
      const param = /^@param\s+(\w+)\s+(.+)$/.exec(line);
      if (!param) throw new Error(`${id}: missing @param text`);
      return {
        name: param[1],
        description: param[2],
        type: id.startsWith("FRICTION_FACTOR_WITH") && param[1] === "method" ? "string" : "number",
        dimensionality: "scalar",
      };
    });
  functions.push({
    id,
    name: id,
    description,
    parameters,
    // A _U function gives one row (value, std_dev, note), so its result is a matrix of mixed cells.
    result: id.endsWith("_U")
      ? { type: "any", dimensionality: "matrix" }
      : { type: id === "METHOD_NAME" ? "string" : "number", dimensionality: "scalar" },
  });
}
if (!functions.length) throw new Error("No custom functions found");
const output = path.join(root, "excel/generated/functions.json");
const expected = JSON.stringify({ functions }, null, 2) + "\n";
if (check) {
  const actual = readFileSync(output, "utf8").split("\n");
  let id = functions[0].id;
  for (const [index, line] of expected.split("\n").entries()) {
    const match = /"id": "([^"]+)"/.exec(line);
    if (match) id = match[1];
    if (line !== actual[index])
      throw new Error(`${id}: functions.json differs at line ${index + 1}`);
  }
  if (actual.length !== expected.split("\n").length)
    throw new Error(`${id}: functions.json differs at line ${expected.split("\n").length}`);
} else writeFileSync(output, expected);
