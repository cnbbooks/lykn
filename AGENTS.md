# AGENTS.md — The Lykn Book

This file provides guidance to Codex, Claude, and compatible coding agents when working in this repository.

## What this repo is

The Lykn Book — *And Now for Something Completely Parenthetical: A Lisp
Flavoured JavaScript*. An mdBook project; content in `src/`, published to
<https://cnbbooks.github.io/lykn/>.

## Resources for writing and maintaining the Book

Load `collaboration-framework` from the session’s skill catalog for ongoing
work. Choose the other resources according to the task.

- Before writing or revising chapters, read
  `~/lab/lykn/book-writers-guide/authoring-guide.md` for the Book’s voice,
  chapter structure and example verification. This guide lives in the
  separate `lykn-writers-guide` repository.
- For Lykn examples, use `skills/lykn/SKILL.md` and `docs/guides/` in the
  language worktree for the edition you’re teaching. For 0.6.x, start at
  `~/lab/lykn/lang/.worktrees/0.6.x/skills/lykn/SKILL.md`. This supersedes
  the older skill path in the authoring guide.
- For Rust work, load `rust-guidelines`. For JavaScript or Deno work, load
  `javascript-deno-guidelines`. Look up both by name in the skill catalog.

## Where to plan work

Plan new chapters, corrections, illustrations and reorganisation on the
Book repository’s `planning` branch. Start at `.worktrees/planning/README.md`
in the main Book checkout. Use the collaboration framework’s project, arc,
slice and ledger conventions. Edit the manuscript in a Book source worktree.
Keep the orphan planning history separate from source.

The repository delivering each change owns its plan.

- Language changes and tools shipped with Lykn belong in `lang`.
- A tool maintained in another repository owns its own changes there.
  For example, a separately maintained `lykndoc` would plan its generator
  work in its own repository.
- Plan official integration of a third-party tool in `lang`. If integration
  needs upstream changes, link the integration project to the upstream
  project and verify both sides separately.

When a lesson exposes a missing capability, record the exact reader task and
resume point in the Book ledger. Pause the affected authoring, follow the
change to its owning repository, then replay the task with the delivered
version before resuming in order.

### Historical edition work

The 0.6.0 edition gated a language release. Its closed record stays on
`lang`’s `planning` branch under
`project02-language-toolchain-alignment/arc16-book-0.6.0-edition/`.
Retain its evidence, existing release obligations and discovery IDs.
This edition-specific arrangement also explains older routing language in
the writers’ guide. Use the ownership rules above for new work.

Reserve `design/docs/{05-active,06-final}/` for promoted design decisions.
Keep durable plans on the planning branch. The historical lost handoff
`D-2607-8HTN` explains why a destination needs a real tracked record.

## Instruction file convention

`AGENTS.md` is the canonical instruction file. `CLAUDE.md` remains a tracked
symlink to `AGENTS.md` for compatibility with agents that still probe for the
older filename. Preserve that relationship.

## `workbench/` is gitignored scratch

Nothing durable and nothing cited by another document may live there. If an
artifact is worth referencing, it goes to a tracked home first. A path cited in
a tracked document must resolve in git before that document lands. This rule
exists because the dogfooding friction log and the book's entire 6–8 iteration
program sat untracked in `workbench/` while committed documents pointed at them.

## Code fences

Through 0.6.0, lykn code blocks use ` ```lisp `, **not** ` ```lykn ` — the
Linguist submission is deferred to 0.7.0+. The 0.6.0 book-fence gate is now:

```sh
/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn test --docs src --fence lisp
```

Use `--fence lisp --fence lykn` for a mixed-tag sweep. Record actual
pass, fail and skip counts in the Book slice. Run complete examples with
the release-worktree `lykn` wrappers and check the promised output.
A successful fence check alone cannot establish runtime behaviour.
Do not treat `deno test test/book/` as a universal Book gate.

## Current 0.6.0 authoring truth

- Lykn-owned workflows use `lykn` wrappers (`lykn check`, `lykn test`,
  `lykn fmt`, `lykn lint`, `lykn build`, `lykn run`, `lykn dist`, `lykn publish`)
  unless a passage is specifically teaching Deno itself.
- Prefer top-level `(exports ...)` forms for module exports. Inline export
  wrappers remain compatibility syntax, not the preferred teaching surface.
- Use `bind` for names that belong to the surrounding scope. Use surface
  `let` for several related local values or destructured inputs used by one
  computation; its sequential bindings are immutable and visible only in its
  body. Keep derived values local when they only initialize one surrounding
  binding. Retain declaration examples, conditional bindings, effects and
  interop forms when they teach those concepts. Group related module-scope
  `bind` declarations only when distinct definitions, exports or module
  initialization need them, and add a brief comment explaining that wider
  scope. Independent module declarations need no routine comment.
- Use `cond` for multi-branch conditionals when it fits the lesson.
- The Rust CLI is the primary authoring and verification path. The JS/Deno
  compiler is also a maintained implementation path; do not describe it as
  limited to browser use.
- Source trees may contain user-owned non-Lykn files. The 0.6.0 package/source
  ownership floor is about which Lykn files the toolchain owns, not a blanket
  ban on other files.

## Defect routing

Keep editorial corrections in Book planning. For language or shipped tooling
defects, read `backlog/README.md` on the language planning branch and record
the finding in its `backlog/discoveries.md`. Follow the upstream project’s
process for other tools. Keep the Book’s dependency open until the destination
exists and contains the finding. Preserve failures and avoid teaching a
workaround as the intended behaviour.

## Tools

`tools/book-audit/fences.lykn` — the fence-extraction tool, written in lykn as a
dogfooding exercise. Its friction log is the arc16 design material cited above.

## Commit messages

Every assistant-authored commit message includes these trailers:

```
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```
