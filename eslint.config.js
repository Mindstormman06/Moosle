import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import tseslint from "typescript-eslint";

export default defineConfig(
  { ignores: ["dist/", "src-tauri/", "target/", "scripts/", "src/bindings.ts", "vite.config.ts"] },
  js.configs.recommended,
  tseslint.configs.strictTypeChecked,
  {
    languageOptions: {
      parserOptions: { projectService: { allowDefaultProject: ["eslint.config.js"] } },
    },
    rules: {
      "no-console": "error",
      "@typescript-eslint/no-restricted-imports": [
        "error",
        {
          patterns: [
            { group: ["@tauri-apps/*"], message: "Only src/actions.ts talks to Tauri." },
            { group: ["**/bindings"], allowTypeImports: true, message: "Call commands through src/actions.ts." },
          ],
        },
      ],
    },
  },
  {
    files: ["src/actions.ts"],
    rules: { "@typescript-eslint/no-restricted-imports": "off" },
  },
);
