## What Does a Missing Customer Weigh?

Suppose you look up a customer and get back `Option:None`. A colleague
looks up the shipping weight of a parcel and gets exactly the same answer.
Can you add the two answers together?

It's a silly question. But notice how much you knew when you answered it.
You remembered what each lookup *would have found*. Neither value told
you that. The question you asked did.

### Start with a parcel

Try this complete program. We declare our own `Option` because the compiler
doesn't supply the constructors for us.

```lisp,run
(type Option (Some :number value) None)

(bind weight (Option:Some 0))
(console:log
  (match weight
    ((Option:Some grams) (template grams " g"))
    (Option:None "unknown")))
```

That prints `0 g`. A weight of zero is information. Replace
`(Option:Some 0)` with `Option:None` and you get `unknown`.
Testing the number for truthiness would have thrown away that distinction.

For the customer lookup we'd like to keep the two cases and change just
one thing, the type of the value inside `Some`. Give that changing part
a name.

```lisp,run
(type (Option T)
  (Some :T value)
  None)
```

Read the first line aloud. “An Option of T.” The head introduces `T`.
The field uses it as `:T`, in exactly the place where we wrote `:number`.
`None` doesn't mention `T` at all. It still belongs to the family.

> **What you can try today.** Save each declaration example in its own
> file and run `lykn check`. A file that declares a parameterized family
> currently accepts only top-level type declarations. The compiler checks
> their relationships and emits no constructors for those families yet.
> Use the concrete programs here to run the examples that create values.

### Two questions, two slots

Suppose the lookup can also fail because the server is unavailable.
“The server answered and found no parcel” and “the server never answered”
call for different actions. Where would you put the second possibility?

```lisp,run
(type (Option T) (Some :T value) None)
(type (Result T E) (Ok :T value) (Err :E error))

(type (Lookup A)
  (Reply (:Result (:Option :A) :string) answer))
```

Read the type of `answer` from the outside in. `Result` asks two questions.
What does a successful reply contain? An `Option` of whatever we asked
for. What explains a failure? A string. Now read it from the inside out.
If `A` stands for a weight, the three possibilities are a measured weight,
a successful search with no weight on file, and a failed search.

Count the slots. `Reply` has **one field**. Its type, `Result`, takes
**two type arguments**. That's the distinction behind the word *arity*.
Can you find the missing piece in this file?

```lisp,skip
(type (Result T E) (Ok :T value) (Err :E error))
(type (Lookup A) (Reply (:Result :A) answer))
```

`:A` fills the success slot. The compiler still needs a type for the
error. Keep a single field and supply both arguments.

```lisp,run
(type (Result T E) (Ok :T value) (Err :E error))
(type (Lookup A) (Reply (:Result :A :string) answer))
```

### Which T?

The two `T`s in `Option` and `Result` belong to different declarations.
They're as independent as the `x`s in two functions. Here's a slightly
nastier puzzle. Which field always has the type declared on the first line?

```lisp,run
(type T Token)
(type (Box T) (Wrap :T value))
(type (Parcel A) (Pack :T label :A contents))
```

In `Box`, the nearest declaration of `T` is right there in `(Box T)`.
The type of `value` varies with the box. In `Parcel`, the only parameter
is `A`. The `:T` on `label` therefore names the family on the first line.
Every parcel has a label of that fixed type. Only its contents vary.
This rule of looking up a name where it was written is *lexical scope*.

Try renaming just the binder in `(Box T)` to `U`. The file still checks,
but the meaning changes. Now `value` has the fixed type `T` too. To keep
the original meaning, change the field to `:U` in the same edit.

### One step at a time

```lisp,run
(type (List T)
  Nil
  (Cons :T head (:List :T) tail))
```

Imagine taking a weight off the front of a list of weights. What's left?
Another list of weights. That's why the tail repeats `:T` unchanged.
The compiler can check this *regular recursion* by comparing the
arguments with the original slots. It never has to unroll the list.
Changing the argument on the way round, swapping two slots or making
two families depend on one another falls outside this rule.

### When you need a value

Here's a runnable, concrete `Result` for a shipping desk. Try both inputs.

```lisp,run
(type Result (Ok :number value) (Err :string error))

(func weigh
  :args (:number grams)
  :returns :Result
  :body (if (< grams 0) (Result:Err "check the scale") (Result:Ok grams)))

(for-of grams #a(0 -1)
  (console:log
    (match (weigh grams)
      ((Result:Ok n) (template n " g"))
      ((Result:Err reason) reason))))
```

The desk prints `0 g` and then `check the scale`. We anticipated a bad
reading and gave the caller a way to respond. An unexpected exception
still propagates. We haven't caught every programming error and blamed
the scales.

And the missing customer? The question tells us whether we were looking
for a customer or a weight. A type parameter lets us write that down
even in the case that carries no value.
