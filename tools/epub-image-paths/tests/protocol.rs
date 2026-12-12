use std::io::{self, Write};
use std::process::{Command, Output, Stdio};

use mdbook_epub_image_paths::{CoverPolicy, Error, preprocess, run_preprocessor};
use serde_json::Value;

const BOOK_README: &str = include_str!("../../../src/README.md");
const MDBOOK_ATTRIBUTION: &str = include_str!("../../../src/redirects/mdbook.html");

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_mdbook-epub-image-paths")
}

fn invoke(arguments: &[&str], input: Option<&str>) -> Output {
    let mut command = Command::new(binary());
    command.args(arguments);
    if input.is_some() {
        command.stdin(Stdio::piped());
    } else {
        command.stdin(Stdio::null());
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().expect("start the native preprocessor");
    if let Some(input) = input {
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(input.as_bytes())
            .expect("write protocol fixture");
    }
    child.wait_with_output().expect("collect process output")
}

#[test]
fn ebook_small_cover_uses_the_actual_book_source() {
    let policy = CoverPolicy::new().expect("built-in cover patterns are valid");
    let result = policy.rewrite_content("README.md", BOOK_README);

    assert!(result.contains("[cover-large]: images/cover.png"));
    assert!(!result.contains("images/cover-large.png"));
    assert!(BOOK_README.contains("[cover-large]: images/cover-large.png"));
}

#[test]
fn nested_image_paths_still_resolve() {
    let policy = CoverPolicy::new().expect("built-in cover patterns are valid");
    let source = "![Chapter](../../images/ch2.png)";

    assert_eq!(
        policy.rewrite_content("part1/chapter2/README.md", source),
        source
    );
}

#[test]
fn cover_substitution_covers_inline_and_html_images() {
    let policy = CoverPolicy::new().expect("built-in cover patterns are valid");
    for (source, expected) in [
        (
            "![Cover](images/cover-large.png)",
            "![Cover](images/cover.png)",
        ),
        (
            "<img src=\"images/cover-large.png\">",
            "<img src=\"images/cover.png\">",
        ),
    ] {
        assert_eq!(policy.rewrite_content("README.md", source), expected);
    }
}

#[test]
fn external_images_and_fragments_stay_unchanged() {
    let policy = CoverPolicy::new().expect("built-in cover patterns are valid");
    let source = concat!(
        "![HTTPS](https://example.com/cover-large.png)\n",
        "![HTTP](http://example.com/cover-large.png)\n",
        "![Protocol relative](//example.com/cover-large.png)\n",
        "![Mail](mailto:cover@example.com)\n",
        "![Telephone](tel:+10000000000)\n",
        "![Data](data:image/png;base64,abc)\n",
        "![File](file:///images/cover-large.png)\n",
        "![Root](/images/cover-large.png)\n",
        "[section]: #cover\n",
    );

    assert_eq!(policy.rewrite_content("part1/README.md", source), source);
}

#[test]
fn nested_cover_keeps_its_relative_path() {
    let policy = CoverPolicy::new().expect("built-in cover patterns are valid");

    assert_eq!(
        policy.rewrite_content("preface/README.md", "[cover]: ../images/cover-large.png"),
        "[cover]: ../images/cover.png"
    );
}

#[test]
fn only_epub_renderer_is_supported_by_the_process() {
    let epub = invoke(&["supports", "epub"], None);
    assert_eq!(epub.status.code(), Some(0));
    assert!(epub.stdout.is_empty());
    assert!(String::from_utf8_lossy(&epub.stderr).contains("epub-image-paths"));

    for renderer in ["html", "EPUB"] {
        let unsupported = invoke(&["supports", renderer], None);
        assert_eq!(unsupported.status.code(), Some(1));
        assert!(unsupported.stdout.is_empty());
        assert!(String::from_utf8_lossy(&unsupported.stderr).contains("epub-image-paths"));
    }
}

#[test]
fn preprocessor_preserves_current_and_legacy_shapes_and_returns_only_book() {
    let input = r#"[
      {"renderer":"epub","context-extra":{"keep":true}},
      {
        "unknown":{"nested":[1,2.50,1234567890123456789012345678901234567890]},
        "items":[
          {"Chapter":{"name":"cover","path":"README.md","content":"[cover-large]: images/cover-large.png\n","extra":{"keep":"me"},"sub_items":[{"Chapter":{"name":"nested","path":"part1/chapter2/README.md","content":"![Chapter](../../images/ch2.png)","numeric":987654321098765432109876543210}}]}},
          {"Separator":null},
          17
        ],
        "sections":[{"Chapter":{"path":"README.md","content":"[cover-large]: images/cover-large.png"}}],
        "numeric":1234567890123456789012345678901234567890
      }
    ]"#;
    let expected = r#"{
      "unknown":{"nested":[1,2.50,1234567890123456789012345678901234567890]},
      "items":[
        {"Chapter":{"name":"cover","path":"README.md","content":"[cover-large]: images/cover.png\n","extra":{"keep":"me"},"sub_items":[{"Chapter":{"name":"nested","path":"part1/chapter2/README.md","content":"![Chapter](../../images/ch2.png)","numeric":987654321098765432109876543210}}]}},
        {"Separator":null},
        17
      ],
      "sections":[{"Chapter":{"path":"README.md","content":"[cover-large]: images/cover-large.png"}}],
      "numeric":1234567890123456789012345678901234567890
    }"#;

    let output = invoke(&[], Some(input));
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stderr).contains("epub-image-paths"));
    let actual: Value = serde_json::from_slice(&output.stdout).expect("book JSON on stdout");
    let expected: Value = serde_json::from_str(expected).expect("expected JSON fixture");
    assert_eq!(actual, expected);
    assert!(actual.get("context-extra").is_none());

    let legacy_input = r#"[{"context":true},{"sections":[{"Chapter":{"path":"README.md","content":"![Cover](images/cover-large.png)","sub_items":[]}}],"unknown":false}]"#;
    let legacy_output = invoke(&[], Some(legacy_input));
    assert_eq!(legacy_output.status.code(), Some(0));
    let actual: Value = serde_json::from_slice(&legacy_output.stdout).expect("legacy book JSON");
    let expected: Value = serde_json::from_str(
        r#"{"sections":[{"Chapter":{"path":"README.md","content":"![Cover](images/cover.png)","sub_items":[]}}],"unknown":false}"#,
    )
    .expect("legacy expected JSON");
    assert_eq!(actual, expected);
}

#[test]
fn attribution_remains_a_link_in_the_actual_redirect_source() {
    assert!(!MDBOOK_ATTRIBUTION.contains("http-equiv"));
    assert!(MDBOOK_ATTRIBUTION.contains("href=\"https://github.com/rust-lang/mdbook/\""));
}

#[test]
fn cover_matching_preserves_titles_quotes_and_noncover_references() {
    let policy = CoverPolicy::new().expect("built-in cover patterns are valid");
    let source = concat!(
        "![Cover](images/cover-large.png \"book cover\")\n",
        "[cover]: images/cover-large.png 'small cover'  \n",
        "![Other](images/chapter.png)\n",
        "<img class=\"cover\" src='images/cover-large.png'>\n",
    );
    let expected = concat!(
        "![Cover](images/cover.png \"book cover\")\n",
        "[cover]: images/cover.png 'small cover'  \n",
        "![Other](images/chapter.png)\n",
        "<img class=\"cover\" src='images/cover.png'>\n",
    );

    assert_eq!(policy.rewrite_content("README.md", source), expected);
}

#[test]
fn posix_cover_paths_normalize_only_the_cover_target() {
    let policy = CoverPolicy::new().expect("built-in cover patterns are valid");
    for (chapter, source, expected) in [
        (
            "README.md",
            "![Cover](./images//cover-large.png)",
            "![Cover](images/cover.png)",
        ),
        (
            "preface/README.md",
            "[cover]: ../images/./cover-large.png",
            "[cover]: ../images/cover.png",
        ),
        (
            "part1/chapter2/README.md",
            "![Other](../../../images/cover-large.png)",
            "![Other](../../../images/cover-large.png)",
        ),
        (
            "README.md",
            "![Cover](images\\cover-large.png)",
            "![Cover](cover.png)",
        ),
    ] {
        assert_eq!(policy.rewrite_content(chapter, source), expected);
    }
}

#[test]
fn invalid_json_and_malformed_selected_shapes_fail_without_stdout() {
    for input in [
        "not JSON",
        "{}",
        "[]",
        "[null]",
        "[null, null]",
        "[null, 3]",
        "[null, {\"items\":null}]",
        "[null, {\"items\":[{\"Chapter\":3}]}]",
        "[null, {\"items\":[{\"Chapter\":{\"path\":7}}]}]",
        "[null, {\"items\":[{\"Chapter\":{\"content\":false}}]}]",
        "[null, {\"items\":[{\"Chapter\":{\"sub_items\":{}}}]}]",
        "[null, {\"sections\":{}}]",
    ] {
        let output = invoke(&[], Some(input));
        assert_eq!(output.status.code(), Some(1), "input: {input}");
        assert!(output.stdout.is_empty(), "input: {input}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("epub-image-paths"),
            "input: {input}"
        );
    }
}

#[test]
fn usage_errors_and_bare_separator_fail_without_stdout() {
    for arguments in [
        vec!["unknown", "value"],
        vec!["supports"],
        vec!["supports", "epub", "extra"],
        vec!["--"],
        vec!["supports", "epub", "--"],
        vec!["--help"],
        vec!["--version"],
    ] {
        let output = invoke(&arguments, None);
        assert_eq!(output.status.code(), Some(1), "args: {arguments:?}");
        assert!(output.stdout.is_empty(), "args: {arguments:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("epub-image-paths"),
            "args: {arguments:?}"
        );
    }
}

struct BrokenReader;

impl io::Read for BrokenReader {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("read failed"))
    }
}

struct BrokenWriter;

impl Write for BrokenWriter {
    fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("write failed"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Default)]
struct FlushFailingWriter {
    bytes: Vec<u8>,
}

impl Write for FlushFailingWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("flush failed"))
    }
}

#[test]
fn stream_failures_propagate_as_io_errors() {
    assert!(matches!(
        run_preprocessor(BrokenReader, Vec::new()),
        Err(Error::Io(_))
    ));

    assert!(matches!(
        run_preprocessor(
            br#"[{"context":null},{"items":[]}]"#.as_slice(),
            BrokenWriter
        ),
        Err(Error::Io(_))
    ));
}

#[test]
fn deferred_writer_flush_errors_are_reported() {
    let input = br#"[{"context":true},{"items":[]}]"#;
    let mut writer = FlushFailingWriter::default();

    let result = run_preprocessor(input.as_slice(), &mut writer);

    assert!(!writer.bytes.is_empty(), "valid output bytes were accepted");
    assert!(matches!(result, Err(Error::Io(_))));
}

#[test]
fn missing_or_null_content_still_visits_nested_chapters() {
    let mut book: Value = serde_json::from_str(
        r#"{"items":[{"Chapter":{"path":"README.md","content":null,"sub_items":[{"Chapter":{"path":"README.md","content":"![Cover](images/cover-large.png)"}}]}}]}"#,
    )
    .expect("valid starting JSON");
    let payload = serde_json::json!([null, book.clone()]);
    assert_eq!(
        preprocess(payload)
            .expect("null content is skipped while nested content is processed")
            .pointer("/items/0/Chapter/sub_items/0/Chapter/content")
            .and_then(Value::as_str),
        Some("![Cover](images/cover.png)")
    );

    book["items"][0]["Chapter"]["content"] = Value::Bool(true);
    assert!(matches!(
        preprocess(serde_json::json!([null, book])),
        Err(Error::Shape { .. })
    ));
}
