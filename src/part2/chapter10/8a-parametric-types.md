## What Does a Missing Customer Weigh?

Suppose you look up a customer and get back `Option:None`. A colleague
looks up the shipping weight of a parcel and gets exactly the same answer.
Can you add the two answers together?

It's a silly question. But notice how much you knew when you answered it.
You remembered what each lookup *would have found*. Neither value told
you that. The question you asked did.

> **Design preview.** The first two examples run on the current compiler.
> The remaining examples explore the agreed design for parameterized
> data types. Later sections cover the agreed function design and a
> speculative constraint syntax. Generic forms await compiler support. We declare our
> own types here, so there's no dependency on an implicit prelude.

### Change one thing

Here's a perfectly serviceable type for the weight in grams.

```lisp,run
(type Option (Some :number value) None)

(bind weight (Option:Some 0))
(console:log
  (match weight
    ((Option:Some grams) (template grams " g"))
    (Option:None "unknown")))
```

That prints `0 g`. A weight of zero is information. Try replacing
`(Option:Some 0)` with `Option:None` and you get `unknown`.

Here's something else we can already do. Start with a value, then give
the same value an explicit type.

```lisp,run
(bind age 42)
(bind :number years 42)
(console:log age years)
```

Keep both of those ideas handy. For a customer lookup we'd like to keep
`Some` and `None` and change just the type of the thing inside `Some`.
Give the changing part a name.

```lisp,skip
(type (Option T)
  (Some :T value)
  None)
```

Read the first line aloud. “An Option of T.” The declaration introduces
`T`. Inside the declaration, `:T` goes wherever we used to put `:number`.
Choose `:number` for T and you have our original example. Choose `:Customer`
and the very same recipe describes a lookup.

What if the lookup itself can fail? Give the failure a name of its own.

```lisp,skip
(type (Result T E)
  (Ok :T value)
  (Err :E error))
```

Cover the cases with your hand. From `(Result T E)` alone you can predict
how many choices you'll have to make. Uncover the cases to see where
each choice goes. The two declarations use the letter T independently.

### One question per pair of parentheses

| Type | Read it aloud |
| --- | --- |
| `:number` | A number |
| `:Customer` | A customer |
| `(:Option :Customer)` | Perhaps a customer |
| `(:Result :Customer :LookupError)` | A customer or a lookup error |
| `(:Result (:Option :Customer) :LookupError)` | Did the lookup work? If so, was there a customer? |
| `(:Tree (:Option :number))` | A tree whose leaves can each hold a number or be empty |

That last one is worth drawing. Here a branch has exactly two children,
each a tree with the **same** choice of T.

```lisp,skip
(type (Tree T)
  (Leaf :T value)
  (Branch (:Tree :T) left (:Tree :T) right))

(bind (:Tree (:Option :number)) samples
  (Tree:Branch (Tree:Leaf (Option:Some 17))
               (Tree:Leaf Option:None)))
```

There are two leaves. Only one measurement was taken. If we had written
`(:Option (:Tree :number))` instead, we could say that the whole tree
was missing. Where would we put the missing measurement?

### A declaration, a type and a value

```lisp,skip
(type Customer (Record :string name))
(type LookupError Unavailable Denied)
(bind alice (Customer:Record "Alice"))
(bind customer alice)

(bind (:Result :Customer :LookupError) found (Result:Ok customer))
```

* `(Result T E)` introduces the two names in a declaration.
* `(:Result :Customer :LookupError)` fills in both slots in a type.
* `(Result:Ok customer)` builds one value, carrying one customer.

The leading colon is a useful landmark. `(Result :Customer :LookupError)`
looks like a call to a value named `Result`. In a type slot we write
`(:Result :Customer :LookupError)`. The colon *inside* `Result:Ok` picks
a case belonging to Result.

### How much can a constructor tell us?

```lisp,skip
(bind present (Option:Some alice))
(bind absent Option:None)
(bind success (Result:Ok alice))
```

Try reading down those lines with a pencil. Cross off each type parameter
as you discover its value. On line one the customer accounts for T.
On line two you have no pencil marks at all. On line three you know T,
but you still have E. **Which failure did a successful lookup avoid?**

The last two lines deliberately lack context. Use the same place we put
`:number` in the age example to supply it.

```lisp,skip
(bind (:Option :Customer) absent Option:None)
(bind (:Result :Customer :LookupError) success (Result:Ok alice))
(bind (:Result :number :string) answer (Result:Ok 42))
```

Read each line as *type, name, initializer*. Change `42` to `"42"`.
The annotation now gives the checker a reason to complain. It doesn't
convert the string. And each use of the empty case can answer a fresh
question, even when the runtime shares one empty value.

Look at the direction the information travels.

```text
       Inference                 Checking

   (Option:Some alice)       (:Option :Customer)
            │                         │
            ▼                         ▼
   (:Option :Customer)           Option:None
```

On the left we start with an expression and discover its type. On the
right we start with a type and ask whether the expression fits. A checker
that works in both directions is called *bidirectional*. You just used
both directions in one binding when you checked `(Result:Ok 42)`.

Sometimes the rest of the expression supplies the answer for free.
Suppose `found-it` is a boolean.

```lisp,skip
(bind delivery (if found-it (Result:Ok 42) (Result:Err "missing")))
(bind uncertain (if found-it (Result:Ok 42) (throw (new Error "missing"))))
```

In `delivery` the two normal exits between them tell us everything,
`(:Result :number :string)`. In `uncertain` the exception leaves the
computation. Its message never appears in an `Err`. We still need E.
Two numeric successes would leave exactly the same gap. A numeric success
and a string success would disagree about T.

An argument and a return type can supply context too.

```lisp,skip
(func anonymous-customer
  :args ()
  :returns (:Option :Customer)
  :body Option:None)

(func greet
  :args ((:Option :Customer) who)
  :returns :string
  :body
  (match who
    ((Option:Some person) person:name)
    (Option:None "Welcome, traveller")))

(greet Option:None)
```

In the last line, read the signature of `greet` backwards into the call.
It tells us exactly what sort of thing is absent. An observer that accepts
anything can't do that.

```lisp,skip
(func inspect-value :args (:any value) :returns :void
  :body (console:log value))

(inspect-value Option:None)
(bind (:Option :Customer) nobody Option:None)
(inspect-value nobody)
```

The first call leaves T unresolved. The second call passes a value whose
type is already settled. Silently filling every hole with `:any` would
make the most useful question disappear.

### A small detour for language designers

Why put the parameters in the head? Try reading the alternatives with
your thumb over the cases.

| Sketch only | What the reader has to work out |
| --- | --- |
| `(type (Result T E) …)` | The head names the family and its two parameters together. |
| `(type Result :params (T E) …)` | Look past the name for another clause. |
| `(type Result (T E) …)` | Is that first list a case or a parameter list? |
| `(type Result<T,E> …)` | A reader that sees a single name needs another grammar inside it. |

There is a real attraction to the second spelling. You can imagine
`(type SortedSet :params (T) :where (…) …)` growing one clause at a
time. We'll come back to that possibility when we discuss constraints.

The same economy explains typed `bind`. We could imagine
`(the (:Option :Customer) Option:None)`, but `the` can already be somebody's
function. `(inst Option:None :Customer)` asks you to learn a new operation.
`(Result:Ok alice :LookupError)` mixes a type argument into a list of values and
leaves you to remember which slot it fills. In the binding, all the type
arguments appear together in declaration order.

Where does the extra name cost us something? In the call to
`inspect-value` above. General expression ascription would let us say
`(inspect-value (the (:Option :Customer) Option:None))` without naming
the value at all. That's a good reason to keep the idea around if we
find ourselves inventing a lot of names just to use them once.

Here's the whole convention on one card. The last two lines are
fragments of a function signature.

```lisp,skip
(type (Result T E) (Ok :T value) (Err :E error))
(bind (:Result :number :string) answer (Result:Ok 42))
:args ((:Result :number :string) outcome)
:returns (:Result :number :string)
```

[Now let's read a configuration file.](8b-config-results.html)
