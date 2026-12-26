import js from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

const SHARED_CODE_QUALITY_RULES = {
  "@typescript-eslint/consistent-type-imports": "error",
  "@typescript-eslint/explicit-function-return-type": [
    "error",
    { allowExpressions: true },
  ],
  "@typescript-eslint/no-explicit-any": "error",
  "no-nested-ternary": "error",
  "no-restricted-syntax": [
    "error",
    {
      selector: "Literal[regex]",
      message:
        "Regular expressions are disallowed; use a structured parser or string helper.",
    },
    {
      selector: "NewExpression[callee.name='RegExp']",
      message:
        "RegExp constructors are disallowed; use a structured parser or string helper.",
    },
    {
      selector: "TSTypeReference[typeName.name='RegExp']",
      message:
        "RegExp types are disallowed; use typed structured parser tokens instead.",
    },
  ],
  "id-length": ["error", { min: 2 }],
  "max-depth": ["error", 3],
  complexity: ["error", 12],
};

export default tseslint.config(
  {
    ignores: [
      "dist",
      "node_modules",
      "e2e-results",
      "playwright-report",
      "test-results",
    ],
  },
  js.configs.recommended,
  ...tseslint.configs.strictTypeChecked,
  {
    files: ["src/**/*.{ts,tsx}"],
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
    plugins: {
      "react-hooks": reactHooks,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      ...SHARED_CODE_QUALITY_RULES,
    },
  },
  {
    files: ["e2e/**/*.ts"],
    languageOptions: {
      parserOptions: {
        project: "./tsconfig.e2e.json",
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      ...SHARED_CODE_QUALITY_RULES,
    },
  },
  {
    files: [
      "src/App.tsx",
      "src/components/**/*.tsx",
      "src/hooks/**/*.ts",
      "src/lib/**/*.ts",
      "src/types/**/*.ts",
      "e2e/**/*.ts",
    ],
    rules: {
      "max-lines": [
        "error",
        { max: 200, skipBlankLines: true, skipComments: true },
      ],
    },
  },
);
