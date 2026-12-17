## The Parser

Parse Markdown source into a list of `Block` values.

### The Main Loop

```lisp
(type Block
  (Heading :number level :string text)
  (Paragraph :string text)
  (CodeBlock :string language :string code)
  (ListBlock :array items)
  (Blockquote :string text)
  Empty)

(func parse-markdown
  :args (:string source)
  :returns :array
  :body
  (bind lines (source:split "\n"))
  (bind blocks (cell #a()))
  (bind i (cell 0))
  (while (< (express i) lines:length)
    (bind line (get lines (express i)))
    (bind (object block consumed) (parse-block lines (express i)))
    (multi-swap!
      ((blocks (fn (:array bs) (conj bs block)))
       (i (fn (:number n) (+ n consumed))))))
  (express blocks))
```

Each iteration reads the current line, identifies the block type, and produces
a `Block` value. The append and cursor advance are one ordered state update:
`blocks` receives the parsed block before `i` advances by its consumed line
count. `multi-swap!` applies clauses from top to bottom.

### Block Detection

```lisp
(func parse-block
  :args (:array lines :number start)
  :returns :object
  :body
  (bind line (get lines start))
  (if (line:match (regex "^#{1,6} "))
    (parse-heading line)
    (if (line:starts-with "```")
      (parse-code-block lines start)
      (if (line:starts-with "- ")
        (parse-list lines start)
        (if (line:starts-with "> ")
          (parse-blockquote lines start)
          (if (= (line:trim) "")
            (obj :block Block:Empty :consumed 1)
            (parse-paragraph lines start)))))))
```

### Heading Parser

The simplest block parser:

```lisp
(func parse-heading
  :args (:string line)
  :returns :object
  :body
  (bind m (line:match (regex "^(#{1,6}) (.+)$")))
  (bind markers (get m 1))
  (obj :block (Block:Heading markers:length (get m 2)) :consumed 1))
```

Regex captures the `#` characters and the text. The heading level is the length of the capture group.

### Code Block Parser

Multi-line — scans forward to the closing fence:

```lisp
(func parse-code-block
  :args (:array lines :number start)
  :returns :object
  :body
  (bind first (get lines start))
  (bind lang (-> (first:slice 3) (:trim)))
  (bind end (cell (+ start 1)))
  (while (and (< (express end) lines:length)
              (not (-> (get lines (express end)) (:starts-with "```"))))
    (swap! end (fn (:number n) (+ n 1))))
  (bind code (-> (lines:slice (+ start 1) (express end))
               (:join "\n")))
  (obj :block (Block:CodeBlock lang code)
       :consumed (+ (- (express end) start) 1)))
```

The page's parser functions are excerpts from `document.lykn`; the declaration
is repeated here as a doctest preamble. Include the canonical declaration from
§2 only once when assembling that module. Helpers return an ordinary envelope
`{block, consumed}`: the `block` field is a locally owned `Block` value, and
the envelope itself is structural. The module's `render-markdown` function is
the only exported result. The list, blockquote, and paragraph helpers are
omitted here; the heading path is assembled and run in the companion proof.
