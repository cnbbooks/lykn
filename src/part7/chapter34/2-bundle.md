## Bundle Size

What does a page actually download? That depends on where you compile
the source. A page that loads precompiled JavaScript needs neither
browser compiler. A playground that compiles Lykn in the browser can
choose the entry that fits its job.

| Entry | What it does | Approximate gzip size |
| --- | --- | ---: |
| `lykn-browser.js` | Compiles ordinary code and runs Lykn script tags | 112 KiB |
| `lykn-browser-modules.js` | Compiles modules from inputs supplied by a host | 121 KiB |

These are standalone measurements from a 0.6 development build. The
second file contains its own compiler. Loading both transfers both
payloads. The exact sizes change with the compiler and bundler.
In a compiler checkout, run `lykn build --browser` to produce both
files and their unminified development versions in `dist/`.

### When a browser needs imported types

Suppose you're building an editor for the
[receipt example](../../part3/chapter16/6-module-design.html#one-receipt-two-names).
You want to check the assignment to `invoice` as the author types,
without running the program. Use the experimental ES module entry
`@lykn/browser/modules` in a workspace that resolves the package, or
load just the classic module compiler.

```html
<script src="lykn-browser-modules.js"></script>
```

The classic entry exposes `lyknModules.buildModules` and
`lyknModules.compile`. The ES module exports the same two functions.
Neither entry discovers script tags, fetches dependencies or runs
the generated program. The host supplies the resolved modules, builds
their products and verifies the actual bytes it will serve. Keep
the returned products with the same compiler instance. Rebuild when
the inputs change.

The ordinary shim still handles `text/lykn` scripts. Its `run` function
rejects typed import options before evaluating any source. For a
production page, [compile ahead of time](../../part6/chapter27/1-running-in-browser.html)
and serve the resulting modules.
