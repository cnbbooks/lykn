## Maranget's Algorithm

Lykn's native analyzer reuses Maranget's pattern usefulness machinery. A
pattern matrix represents clauses as rows and the values being tested as
columns. To ask whether a case is handled, the algorithm specializes the
matrix for that constructor and recursively checks the remaining columns. A
candidate that is still useful identifies an uncovered case or a reachable
clause.

### For `match` Coverage

For a subject whose local qualified constructor and complete owner family have
been proved, the native checker asks whether each declared owner case is useful
against the unguarded rows. The proof can follow supported immutable aliases,
qualified singleton values, and same-owner normal alternatives. A missing case
becomes a diagnostic at the match site. Guards and literal or structural
payload constraints do not provide whole-case coverage. Subjects outside that
proof retain the existing native root-match checks; this chapter does not
promise exhaustive analysis of every expression. The JavaScript analyzer uses
different machinery but enforces this same bounded qualified-family rule.
Chapter 10's exhaustiveness section describes the source boundary and fallback
practice in more detail.

### For `func` Overlap Detection

For multi-clause `func` definitions, the same usefulness machinery helps
identify clauses that overlap. The question differs: the match checker looks
for an uncovered owner case, while overlap checking asks whether a new clause
accepts an input already accepted by an earlier clause.

The two consumers share pattern-analysis code. Their evidence and policies
remain specific to the construct being checked.
