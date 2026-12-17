## Testing

Tests import the compiled JavaScript and use Deno's test runner:

```javascript
import { assertEquals } from "jsr:@std/assert";
import { renderMarkdown } from "../dist/document.js";

Deno.test("parses a heading", () => {
  assertEquals(renderMarkdown("# Hello"), "<h1>Hello</h1>");
});

Deno.test("renders bold inline", () => {
  const html = renderMarkdown("This is **bold** text.");
  assertEquals(html, "<p>This is <strong>bold</strong> text.</p>");
});

Deno.test("renders a code block", () => {
  const md = "```python\nprint('hi')\n```";
  const html = renderMarkdown(md);
  assertEquals(
    html,
    '<pre><code class="language-python">print(\'hi\')</code></pre>'
  );
});
```

Run with `lykn test`. These tests exercise the full pipeline through the
module's string API. They deliberately do not inspect `.tag` or other internal
variant fields: a JavaScript-visible discriminator is not proof of local
`Block` ownership.
