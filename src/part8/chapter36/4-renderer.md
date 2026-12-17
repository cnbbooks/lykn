## The Renderer

Render a list of `Block` values to HTML.

### Block Rendering

```lisp
(type Block
  (Heading :number level :string text)
  (Paragraph :string text)
  (CodeBlock :string language :string code)
  (ListBlock :array items)
  (Blockquote :string text)
  Empty)

(func render-blocks
  :args (:array blocks)
  :returns :string
  :body
  (->> blocks
    (:map render-block)
    (:filter (fn (:string s) (not (= s ""))))
    (:join "\n")))

(func render-block
  :args (:any block)
  :returns :string
  :body
  (match block
    ((Block:Heading level text)
     (template "<h" level ">" (render-inline text) "</h" level ">"))
    ((Block:Paragraph text)
     (template "<p>" (render-inline text) "</p>"))
    ((Block:CodeBlock language code)
     (template "<pre><code class=\"language-" language "\">"
       (escape-html code) "</code></pre>"))
    ((Block:ListBlock items)
     (template "<ul>\n"
       (->> items
         (:map (fn (:string item) (template "  <li>" (render-inline item) "</li>")))
         (:join "\n"))
       "\n</ul>"))
    ((Block:Blockquote text)
     (template "<blockquote>" (render-inline text) "</blockquote>"))
    (Block:Empty "")
    (_ (do (throw (new Error "render-block: value is outside Block"))))))
```

`block` remains an open `:any` input, so retain the unguarded `_` fallback.
This helper is a fragment from `document.lykn`, where `Block` is declared and
locally constructed values use qualified patterns. The open parameter itself
does not establish family membership or prove exhaustiveness. The module
boundary is after rendering, where only a string leaves.

### Inline Rendering

Regex pipeline for bold, italic, code, and links:

```lisp
(func render-inline
  :args (:string text)
  :returns :string
  :body
  (-> text
    (escape-html)
    (:replace (regex "`([^`]+)`" "g") "<code>$1</code>")
    (:replace (regex "\\*\\*([^*]+)\\*\\*" "g") "<strong>$1</strong>")
    (:replace (regex "\\*([^*]+)\\*" "g") "<em>$1</em>")
    (:replace (regex "\\[([^\\]]+)\\]\\(([^)]+)\\)" "g") "<a href=\"$2\">$1</a>")))

(func escape-html
  :args (:string text)
  :returns :string
  :body
  (-> text
    (:replace (regex "&" "g") "&amp;")
    (:replace (regex "<" "g") "&lt;")
    (:replace (regex ">" "g") "&gt;")))

(func render-markdown
  :args (:string source)
  :returns :string
  :body
  (bind blocks (parse-markdown source))
  (render-blocks blocks))

(exports render-markdown)
```

The threading macro makes the pipeline readable: escape, replace code, replace bold, replace italic, replace links. Each step transforms the string. The `Block` declaration is repeated from §2 only as a doctest preamble; include it once when assembling `document.lykn`. This renderer page also omits the other private helper definitions for brevity.
