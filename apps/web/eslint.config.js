import js from '@eslint/js'
import globals from 'globals'
import tseslint from 'typescript-eslint'
import reactHooks from 'eslint-plugin-react-hooks'

export default tseslint.config(
  { ignores: ['dist', 'node_modules', 'playwright-report', 'test-results'] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ['**/*.{ts,tsx}'],
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
    plugins: { 'react-hooks': reactHooks },
    rules: {
      'react-hooks/rules-of-hooks': 'error',
      'react-hooks/exhaustive-deps': 'warn',
      // Design tokens only: raw hex colours are rejected in components.
      'no-restricted-syntax': [
        'error',
        { selector: "Literal[value=/#[0-9a-fA-F]{6}\\b/]", message: 'Use semantic tokens, not hex values.' },
      ],
    },
  },
  { files: ['src/test/**', '**/*.test.*'], rules: { 'no-restricted-syntax': 'off' } },
  // Vendored SmoothUI sources (installed by the shadcn CLI) keep their upstream code; product code is linted strictly.
  { files: ['src/components/smoothui/**'], rules: { 'no-restricted-syntax': 'off', 'react-hooks/exhaustive-deps': 'off', '@typescript-eslint/no-unused-vars': 'off', '@typescript-eslint/no-explicit-any': 'off' } },
)