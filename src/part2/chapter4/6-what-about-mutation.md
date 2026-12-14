## What About Mutation?

You are, at this point, entirely within your rights to ask: "If surface bindings are immutable, how do I do anything stateful?"

### The Short Answer

The tools exist. They're in Chapter 13.

- **For state that changes over time**: use `cell` — a controlled, explicit mutable container with `swap!` and `reset!`
- **For "updating" objects and arrays**: use `assoc`, `dissoc`, and `conj` — surface macros that produce new values via shallow copy instead of mutating the original
- **For JS interop with mutable APIs**: use kernel forms such as `(kernel:let ...)` for JavaScript declarations and direct property assignment

### Why Not Here?

`bind`, surface `let`, and `cell` are different concepts. `bind` names a value in the surrounding scope. Surface `let` names several related values inside one computation. `cell` manages state. JavaScript's `let` combines local naming and reassignment; Lykn gives local immutable computation and mutable state distinct forms.

When you reach Chapter 13, you'll find that cells are simple, explicit, and hard to misuse. The `!` suffix on every mutating operation (`swap!`, `reset!`) makes state changes visible at a glance. But the important thing for now is: immutable bindings are the *default*, not the *only option*. The vast majority of bindings in a typical program never need to change; `bind` and surface `let` handle them.

### A Promise

If at any point in the next eight chapters you find yourself thinking "but I need a mutable variable for this," make a note and keep reading. By Chapter 13, you'll either have found a functional alternative that's cleaner, or you'll learn the `cell` pattern that handles the case explicitly. Either way, the language has you covered.
