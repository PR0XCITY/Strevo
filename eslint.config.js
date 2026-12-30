import js from "@eslint/js";
import hooks from "eslint-plugin-react-hooks";
import ts from "typescript-eslint";

export default ts.config(
  { ignores: ["dist", "target", "src-tauri", "reference", "personal", ".claude"] },
  js.configs.recommended,
  ts.configs.strict,
  { files: ["scripts/**/*.mjs"], languageOptions: { globals: { console: "readonly", process: "readonly" } } },
  { files: ["src/**/*.{ts,tsx}"], ...hooks.configs.flat.recommended },
);
