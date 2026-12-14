## Running Lykn in the Browser

Two paths to the browser.

### Development: The Browser Shim

```html
<script src="lykn-browser.js"></script>
<script type="text/lykn">
  (bind el (document:get-element-by-id "app"))
  (set! el:text-content "Hello from Lykn!")
</script>
```

The browser shim finds `<script type="text/lykn">` tags, compiles them to JavaScript via the bundled JS compiler, and executes the result. Error messages appear in the browser console.

This is the development path — convenient for prototyping. The compiler runs on every page load, so it's not for production.

### Production: Compiled ESM

```sh
mkdir -p dist
lykn compile app.lykn -o dist/app.js
```

```html
<script type="module" src="dist/app.js"></script>
```

Compile once, serve the JavaScript. No runtime compiler runs in the browser.
Modules with package imports also need a browser import map for those packages.

### Which to Use

The shim is useful for rapid prototyping with code that does not use static
imports. It compiles each text/lykn tag and runs the result through indirect
`eval`; static ESM imports such as `@lykn/consl` cannot run through that path.
For Lykn modules that import packages, compile to ESM and load them with a
`type="module"` script plus an import map that resolves each package. The Book's
[local package setup](../../part0/chapter1/1-installing.md#using-the-local-lyknconsl-package)
shows how to map the unpublished local `@lykn/consl` package.

For example, a package-backed Lykn module can log through `consl`:

```lisp
(import "@lykn/consl" consl)
(consl:log "Hello from compiled ESM")
```

Compile that file with `lykn compile`, then load the generated module as ESM.
The browser resolves `@lykn/consl` through the page's import map. The shim and
compiled ESM paths share browser globals, but only the module path supports
static package imports.

Serve the page from the consumer root. Save the Lykn module as `app.lykn` and
compile it with the command above. After copying the staged package to
`target/consumer/package/` as shown in the [local package setup](../../part0/chapter1/1-installing.md#using-the-local-lyknconsl-package), put the import map before the module script:

```html
<script type="importmap">
{
  "imports": {
    "@lykn/consl": "./target/consumer/package/mod.js"
  }
}
</script>
<script type="module" src="dist/app.js"></script>
```

The browser resolves the mapped URL relative to the page. It does not read the
consumer's `project.json`; that file configures the Lykn CLI.
