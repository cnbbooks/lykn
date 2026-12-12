# mdbook-epub-image-paths

This private Rust application provides the book's EPUB-only cover-path
preprocessor. It is not a language feature or a published Cargo package.

## Build and verify

This tool was validated with rustc and Cargo 1.100.1; no lower supported
toolchain version is claimed here. The book root needs Cargo plus the
`rustfmt` and `clippy` components. `make test-build` runs the formatter check,
Clippy with warnings denied, and the native test suite, all from this manifest
with the tracked `Cargo.lock` and the ignored `target/book-tools` output
directory. A normal `mdbook build -d book` invokes the same locked executable
through `book.toml`; Cargo builds it on demand, so there is no separate
installation step.

## Protocol and policy

With no arguments, the executable reads one mdBook `[context, book]` JSON value
from stdin and writes only the transformed book JSON to stdout. It supports
`supports epub` and rejects other renderers. Diagnostics go to stderr. Parse
and selected-shape errors return status 1 before JSON output begins; operating
system write failures are reported even though a failed write may already have
accepted a prefix.

The policy changes only local Markdown inline-image, reference-definition, and
lowercase HTML `img src` references that resolve relative to their chapter to
`images/cover-large.png`. It substitutes the existing `images/cover.png`
without rooting unrelated image paths or normalizing non-target references.
Unknown mdBook JSON fields, legacy `sections`, current `items`, and nested
`sub_items` are retained. The HTML build does not run this EPUB-only
preprocessor.

The native suite uses the actual book cover and attribution sources plus
independent expected strings and process-level protocol fixtures. The retired
Python source is preserved in Git history only; it is not an executable
fallback or validation oracle.
