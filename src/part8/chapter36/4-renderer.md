## The Renderer

Render a list of `Block` values to HTML.

### Block Rendering

```lisp
(type Block
  :constructors
  ((Heading :number level :string text)
   (Paragraph :string text)
   (CodeBlock :string language :string code)
   (ListBlock :array items)
   (Blockquote :string text)
   Empty))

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

`block` is an explicit `:any` input, so the source includes an unguarded
fallback for values outside the listed block forms. The compiler checks a
declared family when a fresh, proved local ADT value establishes that family.
This `:any` parameter does not make that closed-family claim.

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
```

The threading macro makes the pipeline readable: escape, replace code, replace bold, replace italic, replace links. Each step transforms the string.
