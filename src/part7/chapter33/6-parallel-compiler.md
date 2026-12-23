## The Parallel JS Surface Compiler

The repository also maintains a JavaScript surface compiler in
`packages/lang/surface.js`, with its package entry point in
`packages/lang/mod.js`. This path supports the JavaScript and Deno workflows
and the browser shim.

### Two Implementation Paths

The Rust CLI and JavaScript package implement surface compilation for their
respective environments. Cross-compiler tests compare the outputs they are
designed to compare, such as expanded or emitted forms. The implementations
use different analysis machinery, so compare them on a defined source boundary
and behavior.

Suppose a local `Delivery` value is bound to an immutable alias, and the match
handles `Shipped` but omits `Collected`. Both routes reject the incomplete
match. The native CLI reports `missing '(Collected _)'`; strict JavaScript
`lykn(source)` reports `non-exhaustive match: missing '(Delivery:Collected
_)'`. The match must cover the complete family even when the selected value is
known to be `Shipped`. The shared proof covers supported immutable aliases,
qualified singletons, and normal alternatives from the same owner. Imported or
otherwise open subjects remain outside this local proof. [Chapter 10.7](../../part2/chapter10/7-exhaustiveness.html)
shows the examples and boundary in detail.

The native CLI separately requires an unguarded fallback for a direct `:any`
parameter. That policy is distinct from the qualified-family rule above.

### In the Browser

The browser shim uses the JavaScript surface compiler and JavaScript kernel
compiler. The Rust CLI is not part of that browser route. The browser and
strict `lykn(source)` routes share the JavaScript surface analyzer, while the
CLI uses Rust analysis. Their implementations differ, but they enforce the
same bounded qualified-family match rule described above. Other diagnostics
and analysis policies can still differ by route.

### What reaches the application?

The [receipt counter](../../part3/chapter16/6-module-design.html#a-verified-helper)
uses the same helper with a string and a number. Both calls share one
emitted constructor. Using another type at a call site does not
add another copy of the constructor to the program.

In a 0.6 development build, the checked native counter bundled to 1,668
bytes with a frozen outer receipt and 1,663 with a writable receipt.
These are minified JavaScript sizes before compression, measured with
Deno 2.9.6 and `deno bundle --minify` on the generated entry point.

The larger difference came from a control that only printed a message.
It took 24 bytes on its own. Adding a static import of `sell` without
calling it brought the frozen version to 808 bytes. The bundle still
initialized the receipt owner. Removing an unused name and omitting
a module can have different effects, because a module may run code
as soon as it loads. Check the built file before assuming an unused
import costs nothing.
