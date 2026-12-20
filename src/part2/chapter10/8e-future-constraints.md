## When “Any T” Is Too Generous

> **Further ahead.** These are thought experiments. Lykn has reserved
> a place in the design for `:where`. There is no constraint checker or
> dispatch mechanism behind these examples. The keyword remains usable
> as ordinary data.

Suppose I hand you two sealed envelopes. You can hand one straight back
to me. You can swap them. Now I ask you for the larger of the two numbers
inside. Suddenly you need something you didn't need a moment ago.

We can write `identity` knowing absolutely nothing about A. For
`maximum` we need a way to compare values. One perfectly good design
would be to make the caller give us the comparison.

```lisp,skip
(func (maximum-by T)
  :args ((:function (:T :T) :boolean) greater :T a :T b)
  :returns :T
  :body (if (greater a b) a b))
```

What would it look like to let the caller rely on an ordering already
agreed for T? Leave the readable head alone and give the requirement
a line of its own.

```lisp,skip
(func (maximum T)
  :where ((:Ordered :T))
  :args (:T a :T b)
  :returns :T
  :body (? (> a b) a b))
```

Read that as *maximum of T, where T is ordered*. The hard question is
how `>` would find the promised comparison. JavaScript's default coercion
would be a particularly surprising choice for version numbers. Should
`"10"` come before `"2"`? Ask a dictionary and a release manager.

### Put the requirement where the work happens

Here are two example data declarations. The second is a sketch of key
requirements, with the actual bucket machinery left out.

```lisp,skip
(type (SortedSet T)
  :where ((:Ordered :T))
  Empty
  (Node :T value (:SortedSet :T) left (:SortedSet :T) right))

(type (HashMap K V)
  :where ((:Hashable :K) (:Equatable :K))
  Empty
  (Entry :K key :V value))
```

In the map the two requirements both apply to the key. You can use
values you don't know how to hash. You would also want equal keys to
hash alike. Merely finding operations with the right signatures can't
establish that law.

Now reconsider the set. Does counting the nodes require an ordering?
What about drawing the tree? In this separate example we'll put the
values at the nodes and leave the leaves empty.

```lisp,skip
(type (Tree T)
  Leaf
  (Node :T value (:Tree :T) left (:Tree :T) right))

(func (search T)
  :where ((:Ordered :T))
  :args ((:Tree :T) tree :T target)
  :returns (:Option :T)
  :body ...)
```

An ordered search needs a comparison. It also needs the tree to have
been built using that **same** comparison. Having an ordering available
doesn't make an arbitrary tree a search tree. If you can order customers
by name or by account number, there are good reasons to carry the
comparison along with the tree.

### Sometimes it's the pair that matters

```lisp,skip
(func (save-json T)
  :where ((:JsonEncodable :T))
  :args (:string path :T value)
  :returns (:Result :string :FileError)
  :body ...)

(func (convert A B)
  :where ((:Convertible :A :B))
  :args (:A value)
  :returns :B
  :body ...)
```

In the first sketch assume the encoder is total and success returns the
path. A fallible encoder would need a place for its own errors. The
second sketch asks a more interesting question. Can we convert **this**
source into **that** destination? A date might convert to a string or a
timestamp. A call would still need enough context to pick B.

We might have tucked a bound inside the head, as in
`(type (SortedSet (T :Ordered)) …)` or
`(type (HashMap (K :Hashable :Equatable) V) …)`. Which parameter should
own the relationship between A and B? A separate `:where` line gives
that relationship a natural home. It also lets us postpone a much
larger decision. When there are two perfectly good answers, who chooses?
