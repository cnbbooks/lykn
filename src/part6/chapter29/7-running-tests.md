## Running Tests

### A generated provider's four tests

In an existing directory, create a new child and run its own project commands.
The destination must be absent.

```sh
lykn plugin create test-plugin --path .
cd test-plugin
lykn build
lykn test
lykn dist
```

The generated `test/mod_test.lykn` imports the built package through its
placeholder identity. Here is the complete starter for this name.

```lisp
(import-macros "testing" (test is-equal))
(import "@your-scope/test-plugin" (greet))

(test "test-plugin: greeting"
  (is-equal (greet "Hello," "Ada") "Hello, Ada!"))

(test "test-plugin: default-name greeting"
  (is-equal (greet "Hello," "World") "Hello, World!"))

(test "test-plugin: Unicode greeting"
  (is-equal (greet "Hello," "雪") "Hello, 雪!"))

(test "test-plugin: empty-name greeting"
  (is-equal (greet "Hello," "") "Hello, !"))
```

The actual project run should report four passed and zero failed. The
documentation fence checks compilation. Run the generated project to exercise
the assertions. The `testing` and `testing/` imports deliberately retain
`jsr:@lykn/testing@0.5.2` and its subpath prefix. Host and package versions
have independent release histories.

The testing macros expand to Deno tests and an assert import. If loading
dependencies fails before any test name runs, check dependency access and
resolution. The child's `deno.lock` records resolved runtime dependencies
such as assert and internal and may list testing as a workspace declaration.
Review and commit the real lock. The compiler uses its own configuration and
frozen lock. After a successful run, `lykn test -- --cached-only --frozen`
replays the runtime with its cache and lock. Macro acquisition and compilation
can still need their own dependencies.

### The Commands

```bash
# Run all tests
lykn test

# Run tests in a directory
lykn test test/surface/

# Run a specific file
lykn test test/surface/bind_test.lykn

# Filter by name (Deno passthrough after --)
lykn test -- --filter "addition"

# Fail on first failure
lykn test -- --fail-fast

# With coverage
lykn test -- --coverage

# Test documentation
lykn test --docs docs/guides/

# Opt into this book's 0.6.0 lisp fences
lykn test --docs src --fence lisp
```

### Lykn-Specific Flags

`lykn test` recognises three flags of its own:

| Flag | Purpose |
|------|---------|
| `--docs <path>` | Test Markdown/HTML code blocks; repeat for multiple paths |
| `--fence <tag>` | Select a Markdown fence tag for docs mode; repeat for mixed sweeps |
| `--out-dir <dir>` | Write compiled JS to a separate directory |
| `--compile-only` | Compile but don't run |

### Deno Passthrough

Everything after `--` passes through to `deno test`. Filtering, reporters, coverage, watch mode, permissions — all of Deno's test infrastructure is available without `lykn test` needing to know about it.

| Flag | Purpose |
|------|---------|
| `--filter <pattern>` | Run tests matching name pattern |
| `--fail-fast` | Stop on first failure |
| `--parallel` | Run test files in parallel |
| `--coverage` | Collect coverage data |
| `--reporter <name>` | Output format: pretty, dot, tap, junit |
| `--watch` | Re-run on file changes |

Any new Deno test-runner flag works automatically when passed after `--`. `lykn test` doesn't gatekeep — it compiles the Lykn, then gets out of the way.

### Test File Conventions

Project tests normally live under `test/` and use the `_test.lykn` suffix:

```text
my-project/
  project.json
  packages/
    my-app/
      mod.lykn
      math.lykn
  test/
    math_test.lykn
    integration_test.lykn
```

The `_test.lykn` suffix compiles to `_test.js` under `target/lykn/test/`, which Deno runs through the generated test configuration. The source tree stays clean; generated test JavaScript does not sit beside the `.lykn` file that produced it.
