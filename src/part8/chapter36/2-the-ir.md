## The IR: Markdown as `type` Variants

Start with the data. What does a parsed Markdown document look like in memory?

```lisp
(type Block
  (Heading :number level :string text)
  (Paragraph :string text)
  (CodeBlock :string language :string code)
  (ListBlock :array items)
  (Blockquote :string text)
  (Empty))
```

A document is a list of `Block` values inside `document.lykn`. Each variant represents one structural element. Inline formatting — bold, italic, code, links — happens during rendering, not parsing. The type, parser, and renderer share this one lexical owner; only the final HTML string leaves the module.

This declaration is the module's single type definition. The parser and
renderer pages repeat it only as a preamble so their separate documentation
fences compile; copy it once when assembling the source file.

This is the `type`-driven design from Chapter 10. A match on a fresh local `Block` value can be checked against its declared family. Add a `Table` variant later and the local renderer's proved match must account for it. This guarantee is lexical: a plain object with a `tag` property is not thereby a `Block` value.

This is why Lykn has `type` and `match`. A real program has data with known shapes. Making those shapes explicit lets the compiler help.
