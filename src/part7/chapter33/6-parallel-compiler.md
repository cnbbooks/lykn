## The Parallel JS Surface Compiler

The repository also maintains a JavaScript surface compiler in
`packages/lang/surface.js`, with its package entry point in
`packages/lang/mod.js`. This path supports the JavaScript and Deno workflows
and the browser shim.

### Two Implementation Paths

The Rust CLI and JavaScript package implement surface compilation for their
respective environments. Cross-compiler tests compare the outputs they are
designed to compare, such as expanded or emitted forms. Those tests do not
establish that the JavaScript path reports every native analysis diagnostic.

In particular, the native closed-family `match` check depends on the Rust
analyzer proving a fresh local constructor subject and its owner family. This
chapter makes no JavaScript or browser coverage-parity claim for that policy.

| Route | Qualified local case behavior | Closed-family coverage claim |
| --- | --- | --- |
| Native Rust CLI | Resolves the local owner and retains qualified dispatch in checked and stripped output. | Checks unguarded coverage for the fresh fielded local subject the analyzer proves. |
| Public JavaScript Source and browser wrapper | Compile and run qualified local construction and matching. | Do not infer parity with the native closed-family diagnostic; keep a source fallback for open inputs. |

The rows describe only the checked routes exercised for this feature. A
qualified case arm is not evidence that an arbitrary or aliased subject came
from that owner.

### In the Browser

The browser shim uses the JavaScript surface compiler and JavaScript kernel
compiler. The Rust CLI is not part of that browser route. Both paths remain
useful, but their diagnostics and analysis capabilities should be described
according to the route that actually produces them.
