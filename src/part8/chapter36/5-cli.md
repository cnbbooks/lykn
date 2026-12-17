## The CLI Entry Point

```lisp
(import "@lykn/consl" consl)
(import "./document.lykn" document)
(type CliResult
  (Args :object options)
  (CliError :string message))

(async (func main
  :args (:array args)
  :body
  (bind parsed (parse-args args))
  (match parsed
    ((CliResult:Args (obj :input input :output output))
     (bind source (await (read-input input)))
     (bind html (document:render-markdown source))
     (await (write-output output html)))
    ((CliResult:CliError message)
     (consl:error (template "Error: " message))
     (Deno:exit 1)))))

(func parse-args
  :args (:array args)
  :returns :any
  :body
  (bind input (cell null))
  (bind output (cell null))
  (bind i (cell 0))
  (while (< (express i) args:length)
    (bind arg (get args (express i)))
    (if (= arg "-o")
      (do
        (swap! output (fn () (get args (+ (express i) 1))))
        (swap! i (fn (:number n) (+ n 2))))
      (do
        (swap! input (fn () arg))
        (swap! i (fn (:number n) (+ n 1))))))
  (CliResult:Args (obj :input (express input) :output (express output))))

(async (func read-input
  :args (:any path)
  :body
  (if (= path null)
    (await (read-stdin))
    (await (Deno:read-text-file path)))))

(async (func write-output
  :args (:any path :string content)
  :body
  (if (= path null)
    (consl:log content)
    (await (Deno:write-text-file path content)))))

(await (main Deno:args))
```

`CliResult` is local to the CLI module: its two outcomes are ordinary
module-owned cases, not built-in `Result` constructors. `document.lykn` keeps
its separate `Block` family private and exposes `render-markdown`, which
returns a string. The `async` functions handle file I/O with `await`.
