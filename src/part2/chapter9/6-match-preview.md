## A Note on `match`

Many of the control flow patterns in this chapter — nested `if`/`else` chains, `switch` on values, error handling with `Result` — have a better tool waiting in Chapter 10.

```lisp
;; Instead of nested if-else
(type Result (Ok :any value) (Err :string message))

(match response
  ((Result:Ok data) (process data))
  ((Result:Err e) (handle-error e))
  (_ (handle-unrecognized response)))

;; Instead of switch
(match status
  (200 (process-ok))
  (404 (not-found))
  (_ (unknown-status status)))

;; With guards for complex conditions
(match temperature
  (n :when (> n 100) "boiling")
  (n :when (< n 0) "freezing")
  (_ "moderate"))
```

`match` provides bounded exhaustiveness checks for subjects whose local owner
the native analyzer can prove. This preview uses an open `response`, so its
explicit fallback describes unrecognized values; the two constructor arms do
not by themselves prove the subject belongs to `Result`. It also provides
pattern destructuring and guards — conditions attached to individual arms.

When you reach for a chain of `if`/`else` that dispatches on shape or value, consider `match` instead. The next chapter covers it in full.
