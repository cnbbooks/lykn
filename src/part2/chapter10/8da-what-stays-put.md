## What Stayed Put?

You left a thermometer showing 17 degrees. Someone else comes along
and changes the reading. Quick, what does your copy say?

It depends on what you copied.

> This lesson starts with a design puzzle. Generic `Box` and `observe`
> are previews. The four experiments that follow use real local ADTs
> and ordinary JavaScript operations available in Lykn today. We'll
> freeze individual values ourselves. The language currently leaves
> these payload fields writable.

### Two reads, one callback

```lisp,skip
(type (Box T) (Wrap :T value))

(func (observe T)
  :args ((:Box :T) box (:function (:T) :number) callback)
  :returns :T
  :body
  (callback box:value)
  box:value)
```

Put your finger on the first `box:value`. Then move it to the second.
What happened in between? A whole function ran.

```lisp,skip
(bind (:Box :number) temperature (Box:Wrap 17))
(bind alias temperature)

(observe temperature
  (fn (:number n)
    (set! alias:value "surprise!")
    (+ n 1)))
```

This is a deliberate type error. In the design we're exploring, even
writing the number 23 into a frozen case would be an error. For the
moment, imagine an older, writable box and a writer that lives in an
imported JavaScript function. It still has the alias. Checking that the
callback returned a number tells us remarkably little about what the
second read will find.

```text
    temperature ──┐
                  ├──► Wrap { value: 17 }
          alias ──┘            │
                               └──► "surprise!"
```

If we mean “return the reading we showed the callback”, say so directly.

```lisp,skip
(func (observe T)
  :args ((:Box :T) box (:function (:T) :number) callback)
  :returns :T
  :body
  (bind original box:value)
  (callback original)
  original)
```

This version reads the field once. For a number, we've kept the answer.
For an object, we've kept a reference. We'll come back to that distinction.

### Experiment one · keep a number

Let's remove the type error from the puzzle. Our writer will replace
17 with 23. Both are numbers. `Reflect:set` tells the caller whether
the write succeeded, so we can try the same operation before and after
freezing the reading.

```lisp,run
(type Reading (Sample :number value) Missing)
(bind reading (Reading:Sample 17))
(bind alias reading)

(func adjust
  :args (:number n)
  :returns :number
  :body
  (console:log (Reflect:set alias "value" 23))
  (+ n 1))

(func report
  :args (:Reading sample)
  :returns :void
  :body
  (bind original sample:value)
  (adjust original)
  (console:log original sample:value))

(report reading)
(set! alias:value 17)
(Object:freeze reading)
(report reading)
```

```text
true
17 23
false
17 17
```

The first number on each line came from our local binding. The second
came from a fresh read. The first time, `adjust` changed the original
through its other name. The second time, the very same alias reached
the very same object. This time the object refused the write.

Freezing has consequences for everyone holding a reference. In a strict
JavaScript module a direct assignment to that frozen field throws a
`TypeError`. Here we've deliberately used the reflective operation so
that we can see the refusal and keep going.

### Experiment two · keep a reference

Let's put the reading inside an object. This time we'll preserve both
the reference and the number inside it. Predict the three numbers
before running the example.

```lisp,run
(type Parcel (Packed :object item) Empty)
(bind sensor (obj :degrees 17))
(bind parcel (Parcel:Packed sensor))
(Object:freeze parcel)

(bind saved-reference parcel:item)
(bind saved-number saved-reference:degrees)
(set! sensor:degrees 23)

(bind current parcel:item)
(console:log saved-number saved-reference:degrees current:degrees)
```

The answer is `17 23 23`.

```text
    saved-number ─────────────────────────► 17

    parcel ──► Packed { item: • }  frozen
                              │
                              ▼
                     { degrees: 23 } ◄──── sensor
                              ▲
    saved-reference ──────────┘
```

The parcel still holds the exact sensor we put in it. The sensor is
allowed to report a different temperature. Freezing an outer case gives
us a stable field. It would be quite a leap to conclude that we had
also stopped the weather.

### Experiment three · keep the family

You may remember `assoc` from our work with ordinary objects. It gives
us a new object with one field changed. Can we use it to make the next
reading? Try it alongside the constructor.

```lisp,run
(type Reading (Sample :number value) Missing)
(bind first (Reading:Sample 17))
(Object:freeze first)
(bind copy (assoc first :value 18))
(bind next (Reading:Sample 18))

(func describe
  :args (:any input)
  :returns :string
  :body
  (match input
    ((Reading:Sample n) (template "sample-" n))
    (Reading:Missing "missing")
    (_ "other")))

(console:log (JSON:stringify copy) (JSON:stringify next))
(console:log (describe first) (describe copy) (describe next))
```

```text
{"tag":"Sample","value":18} {"tag":"Sample","value":18}
sample-17 other sample-18
```

That middle word is the interesting one. JSON shows you the public
fields. A qualified match can also check which declaration produced the
case. Ordinary copying here loses the hidden owner information. The
constructor puts the new reading in the right family. You still have
the previous reading if you need to plot both.

For a case with several fields, take it apart with `match` and rebuild
the case with the fields you want. When copying a field that contains
a reference, decide explicitly whether the old and new versions should
share that object.

### Experiment four · freeze the map as well

Perhaps we should follow every reference and freeze everything we find.
Let's try the obvious next step on a map.

```lisp,run
(type Parcel (Packed :any item) Empty)
(bind index (new Map))
(bind parcel (Parcel:Packed index))
(Object:freeze parcel)
(Object:freeze index)
(index:set "sensor" 17)
(console:log (Object:is-frozen index) (index:get "sensor"))
```

It prints `true 17`. Freezing the object's own properties leaves the
map's internal collection of entries available to `set`. Even a walk
through an entire graph of objects wouldn't turn every JavaScript
resource in it into an immutable value. And should packing someone
else's map into a parcel give us permission to freeze their map?

### The wider box

What if we simply promised to be careful with the types?

```lisp,skip
(bind (:Box :number) numbers (Box:Wrap 42))
(bind (:Box :any) anything numbers)
(set! anything:value "hello")
(+ numbers:value 1)
```

The second binding is the line to reject. Through one name we'd be
allowed to write a string. Through the other we'd still expect to read
a number. In JavaScript we could end up with `"hello1"`. Widening the
view of a writable box lets a writer break a reader's promise.

The first design keeps those type arguments fixed in both directions,
even when we know the outer case is frozen. The example explains why
the rule matters for writable boxes. Whether we could safely relax it
for some other boxes is a separate question.
If we really want a dynamic box, we can make another one.

```lisp,skip
(bind (:Box :any) anything (Box:Wrap 42))
```

### Four questions worth asking separately

| Question | What would settle it? |
| --- | --- |
| Which declaration produced this value? | Evidence for the nominal owner |
| Which case did we receive? | The case tag together with that owner |
| What did the checker establish at construction? | The static type arguments and the constructor's inputs |
| What may I rely on when I read this field now? | Evidence that survived intervening operations, or a fresh check |

Two uses of the same Result declaration can have different type arguments
and share the same runtime owner. An owner check cannot recover those
erased arguments. Freezing a field after somebody already wrote a bad
value just keeps the bad value in place.

### Which end of the wire gets to decide?

> **Design preview.** The plan for new nominal constructors is to
> freeze the entire outer case before handing it to you. The experiments
> above show the behaviour of the current compiler, where we had to
> do the freezing ourselves.

Suppose a weather station library hands you a reading. You'd like to
attach a note saying “calibrated on Friday”. Could you add a new field
if you left every existing field alone?

With the planned constructors, **no**. Even an extra field changes the
shape of the case. Keep the note alongside the reading. If the station
reports 18 degrees, construct a new reading as we did in experiment
three. If it sends you a parcel containing a live sensor, expect the
sensor to keep changing as it did in experiment two.

Now put yourself in the library author's shoes. You still have a
reference to yesterday's reading. Imagine a customer upgrades their
application and its new compiler quietly freezes every reading it
receives. The next time **your** old library tries to update its own
reading, the write fails. You haven't changed a line of your code.

That's why the promise belongs to the constructor. An older library can
keep returning writable readings until its author migrates it. Adopting
the new contract means checking callers for writes, including callers
that just add notes. Importing the constructor under a shorter name
doesn't change which promise it makes.

There's one last wrinkle. Imagine two functions called `latest`. One
returns a reading constructed by the station. The other parses JSON
from a remote station and promises the same return type in a declaration
file. Which one can you safely take apart with just `Sample` and `Missing`?

For the first, we need evidence that **every** way out of the function
produces a member of this particular family. Knowing the station exports
the right constructor only tells us that the function *could* use it.
For the second, keep a fallback, validate the incoming data and construct
a local reading. Freezing the JSON would preserve exactly what arrived,
including any mistakes.

### Back to the callback

Finally, imagine promising that `map-result` is pure. Its body looks
innocent. What if its callback updates the thermometer, appends to a log
or sends a request? That's a different question from what type it
returns. Describing which effects a higher-order function inherits from
its callback would take another piece of language design. For now,
remember the two reads. When a function runs between them, ask what
else it can reach.
