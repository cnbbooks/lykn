## External Linters: When You Need Them

Use `lykn lint` and `lykn fmt` for Lykn source. Generated JavaScript belongs to the compiler. ESLint and Biome can serve separately maintained JavaScript with specific needs.

### When to Reach for External Linters

- Framework-specific JavaScript plugins: React, Vue, Angular, and their cousins in increasingly elaborate hats
- Organizational standards that already require ESLint
- Custom JavaScript lint rules Deno does not support
- Very large separately maintained JavaScript codebases where Biome's speed matters

<a id="eslint-for-lykn-output"></a>

### ESLint for separately maintained JavaScript

Flat config (`eslint.config.js`):

```javascript
export default [
  {
    ignores: ["target/lykn/**"],
    rules: {
      "eqeqeq": ["error", "smart"],
      "no-unused-vars": ["warn", { "argsIgnorePattern": "^_" }],
      "prefer-const": "error",
    }
  }
];
```

The `"smart"` option for `eqeqeq` allows `== null` while enforcing `===` elsewhere. This can be useful in hand-written JavaScript that deliberately uses a loose null check.

### Biome

Biome is a fast standalone formatter and linter. Use it if your project already standardizes on Biome or needs one binary outside Deno's toolchain. For Lykn source, use `lykn lint` and `lykn fmt`. Use JavaScript tools for separately maintained JavaScript.

### The Recommendation

Start with Lykn's source linter and formatter. Add ESLint or Biome when separately maintained JavaScript has a concrete requirement. Keep generated `target/lykn/` output outside source-style policy.
