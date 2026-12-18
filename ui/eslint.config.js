import js from "@eslint/js";
import { defineConfig, globalIgnores } from "eslint/config";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";

/** Pages lay primitives out. A control drawn by hand is the next one that looks different. */
const ONE_LOOK_PER_CONTROL = [
  {
    selector: "JSXOpeningElement[name.name=/^(button|input|select|textarea)$/]",
    message: "Use Button, Pressable, Input or Select from src/primitives.",
  },
  {
    selector: "JSXOpeningElement[name.name='a']",
    message: "Use Link or ButtonLink, with a destination from src/paths.ts.",
  },
  {
    selector:
      "JSXAttribute[name.name='style'] > JSXExpressionContainer > ObjectExpression > Property:not([key.name=/^(left|right|top|bottom|width|height)$/]):not([key.value=/^--/])",
    message:
      "An inline style only places an element from data. Spacing, colour and type live in CSS tokens.",
  },
];

/** Every place in the app has one address, written once in src/paths.ts. */
const ONE_ADDRESS_PER_PLACE = [
  {
    selector: "JSXAttribute[name.name=/^(to|path)$/] > Literal",
    message: "Use a destination from src/paths.ts.",
  },
  {
    selector: "JSXAttribute[name.name=/^(to|path)$/] > JSXExpressionContainer > TemplateLiteral",
    message: "Use a destination from src/paths.ts.",
  },
  {
    selector: "CallExpression[callee.name='navigate'] > Literal:first-child",
    message: "Navigate to a destination from src/paths.ts.",
  },
];

export default defineConfig([
  globalIgnores(["dist", "src/api/generated", "test-results", "playwright-report"]),
  js.configs.recommended,
  tseslint.configs.strictTypeChecked,
  tseslint.configs.stylisticTypeChecked,
  reactHooks.configs.flat.recommended,
  {
    languageOptions: {
      globals: globals.browser,
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
  },
  {
    files: ["src/**/*.tsx"],
    ignores: ["src/primitives/**", "src/**/*.test.tsx", "src/test/**"],
    rules: { "no-restricted-syntax": ["error", ...ONE_LOOK_PER_CONTROL, ...ONE_ADDRESS_PER_PLACE] },
  },
  { files: ["**/*.js"], extends: [tseslint.configs.disableTypeChecked] },
]);
