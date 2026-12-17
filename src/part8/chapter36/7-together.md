## Putting It All Together

```sh
lykn new mdify
cd mdify

# Write the source files...

lykn test                                    # verify
lykn run packages/mdify/mod.lykn input.md    # run
lykn run packages/mdify/mod.lykn input.md -o output.html  # with output file
```

~200 lines of Lykn source. Compiles to ~250 lines of clean JavaScript. Runs anywhere Deno runs. No `node_modules`. One config file.

The project exercises: a private `Block` family whose qualified constructors
and patterns stay in `document.lykn`; a CLI-local result family for argument
parsing; `async`/`await` for file I/O; and a normal string-returning module
function. The parser's `{block, consumed}` cursor result is a structural
record. The JavaScript tests call the exported renderer and assert HTML, so
they never rely on a tag string to establish nominal identity.
