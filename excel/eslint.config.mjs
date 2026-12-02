import { createRequire } from "node:module";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const tools =
  process.env.RICEMATH_JS_TOOLS ?? path.join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(path.resolve(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = path.dirname(fileURLToPath(import.meta.url));
const projects = ["./tsconfig.json"];
const programs = projects.map((project) => {
  const config = ts.readConfigFile(path.join(root, project), ts.sys.readFile);
  if (config.error)
    throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
  config.config.include.push("tests/**/*.ts");
  const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root, {
    types: ["node"],
    typeRoots: [path.join(tools, "node_modules/@types")],
  });
  if (parsed.errors.length) throw new Error("Invalid Excel TypeScript configuration");
  return ts.createProgram(parsed.fileNames, parsed.options);
});
export default tseslint.config(
  { ignores: ["**/*.js", "**/*.mjs"] },
  tseslint.configs.strictTypeChecked,
  tseslint.configs.stylisticTypeChecked,
  {
    files: ["**/*.ts"],
    languageOptions: {
      parserOptions: {
        project: projects,
        programs,
        tsconfigRootDir: root,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
