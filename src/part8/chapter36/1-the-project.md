## The Project: `mdify`

`mdify` is a CLI tool that converts Markdown to HTML. It reads a file, parses it into a structured intermediate representation, renders it as HTML, and writes the output.

### Supported Features

- Headings: `# H1` through `###### H6`
- Paragraphs
- Bold (`**bold**`) and italic (`*italic*`)
- Inline code (`` `code` ``)
- Fenced code blocks (` ``` `)
- Links (`[text](url)`)
- Unordered lists (`- item`)
- Blockquotes (`> quoted`)

### Usage

```sh
lykn run mdify.lykn input.md
lykn run mdify.lykn input.md -o output.html
```

### Project Structure

```text
mdify/
  project.json
  packages/
    mdify/
      mod.lykn           ← entry point
      document.lykn      ← private Block type, parser, and renderer
  test/
    document.test.js
```

`Block` belongs to one lexical owner: `document.lykn` declares the type and
keeps parsing and rendering together. That module exports only a normal
`render-markdown` function returning a string. The CLI consumes that string;
tests observe rendered output. The private variants do not cross a module
boundary, where a matching tag or object shape could not establish membership.
