## Source Formatting and Linting

<a id="deno-linting-and-formatting"></a>

Deno includes a JavaScript linter (`deno lint`) and formatter (`deno fmt`) built in. Lykn adds a source linter of its own.

### Two Different Linters

```sh
lykn lint packages/my-app test     # lint Lykn source for surface-language issues
lykn build                         # generate JavaScript under target/lykn/build/
deno lint path/to/handwritten.js  # optional: lint separately maintained JS
```

`lykn lint` judges what you wrote before expansion: `require`, unsafe defaults, missing radix arguments, accidental shadowing, method-on-expression traps, and the other source-level patterns from the anti-pattern catalog. `deno lint` judges JavaScript. Both can be useful, but they are not the same tool wearing different hats.

### Formatting

```sh
lykn fmt -w packages/my-app/       # format Lykn source
lykn fmt packages/my-app/mod.lykn # preview without writing
```

The compiler owns generated JavaScript. Report malformed output to the compiler’s maintainers and keep source formatting under Lykn’s control.

### Generated Code Patterns

Compiled JS may contain gensym names, inserted type checks, and IIFEs produced by `match` or position-aware control flow. Those are compiler output. Prefer excluding generated directories from style-only JS checks unless you are deliberately auditing emitted JavaScript.

### Why Not a Separate Default Linter?

The default stack is small: `lykn lint` for Lykn source, `deno lint` and `deno fmt` when you need JavaScript tooling, no `node_modules`, no separate formatter daemon. Biome can still be useful for projects that need it; it is no longer the default Lykn workflow.
