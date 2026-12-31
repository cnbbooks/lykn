## What the fence proves

The [Chapter 29 introduction](../../part6/chapter29/6-documentation-intro.html) introduces the Book gate. The detailed lesson follows here. The [CI documentation check](../../part6/chapter31/4-docs-ci.html) places them in the pipeline.

Run the edition’s visible gate from the Book root.

```sh
lykn test --docs src --fence lisp
```

A bare fence checks compilation. Inspect the reported skips and failures. The generated provider example in [Provider starter](../../part7/tooling37/2-starter.html) has a project context that the standalone Book lacks. Run the generated tests there to check their assertions.

## Reference pages

A reference should link a public declaration to its signature, examples and source. A generator is a future dependency. When one is available, verify its actual commands and inspect the generated links before using it in this workflow.
