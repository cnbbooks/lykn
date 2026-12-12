# `LYKN`

*And Now for Something Completely Parenthetical —
A Lisp Flavoured JavaScript*

[![][cover]][cover-large]

The book is published/updated here:

* <https://cnbbooks.github.io/lykn/>

To set up a local development environment:

1. Make sure you have `mdbook` installed
1. From the terminal, call `make run` (if you don't have `mdbook` installed, you'll see download link displayed)
1. Open the displayed localhost URL in your browser, when the book is being served locally
1. Edit the content in your favourite editor -- content will auto-refresh in the browser

The EPUB-only cover preprocessor is a private Rust tool in
`tools/epub-image-paths/`; Cargo builds it on demand during a normal EPUB
`mdbook build`. Run `make test-build` to check its formatting, Clippy lints,
and native protocol/regression tests. The tool's README documents its protocol
and cover-only path policy.

[//]: ---Named-Links---

[cover]: src/images/cover.png
[cover-large]: src/images/cover-large.png
