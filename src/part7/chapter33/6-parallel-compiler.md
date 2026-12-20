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
