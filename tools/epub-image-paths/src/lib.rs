//! mdBook's EPUB-only cover-path preprocessor.
//!
//! The transform preserves mdBook's JSON tree and changes only local image
//! references that resolve to the book's large cover.

use std::fmt;
use std::io::{Read, Write};

use regex::{Captures, Regex};
use serde_json::Value;

const INLINE_IMAGE_PATTERN: &str = r#"(!\[[^\]]*\]\()([^\)\s#?]+?)(\s+"[^"]*"|\s+'[^']*')?(\))"#;
const REFERENCE_DEFINITION_PATTERN: &str =
    r#"(?m)(^\[[^\]]+\]:\s+)([^\s#?]+?)(\s+"[^"]*"|\s+'[^']*')?(\s*$)"#;
const HTML_IMAGE_PATTERN: &str = r#"(<img\s+[^>]*?src\s*=\s*["'])([^"']+?)(["'])"#;

/// An error encountered while parsing, validating, transforming, or writing
/// the mdBook preprocessor protocol.
#[derive(Debug)]
pub enum Error {
    /// The input or output JSON could not be parsed or serialized.
    Json(serde_json::Error),
    /// The mdBook JSON value did not have the required selected shape.
    Shape {
        /// Location of the malformed value in the `[context, book]` input.
        location: String,
        /// Required shape at that location.
        expected: &'static str,
    },
    /// A policy regular expression could not be compiled.
    Regex(regex::Error),
    /// Reading input or writing transformed output failed.
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(formatter, "invalid JSON: {error}"),
            Self::Shape { location, expected } => {
                write!(
                    formatter,
                    "invalid input at {location}: expected {expected}"
                )
            }
            Self::Regex(error) => write!(formatter, "invalid cover policy pattern: {error}"),
            Self::Io(error) => write!(formatter, "preprocessor I/O failed: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Regex(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::Shape { .. } => None,
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<regex::Error> for Error {
    fn from(error: regex::Error) -> Self {
        Self::Regex(error)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Compiled, cover-only rewriting policy for one book transformation.
#[derive(Debug)]
pub struct CoverPolicy {
    inline_image: Regex,
    reference_definition: Regex,
    html_image: Regex,
}

impl CoverPolicy {
    /// Compiles the three matching scopes used by the book's original policy.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Regex`] if a built-in pattern is invalid.
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inline_image: Regex::new(INLINE_IMAGE_PATTERN)?,
            reference_definition: Regex::new(REFERENCE_DEFINITION_PATTERN)?,
            html_image: Regex::new(HTML_IMAGE_PATTERN)?,
        })
    }

    /// Rewrites the book's large cover reference while preserving other text.
    ///
    /// `chapter_path` is the POSIX-style path mdBook assigns to the chapter.
    /// The returned string is owned; unmatched and non-cover bytes retain
    /// their original contents.
    pub fn rewrite_content(&self, chapter_path: &str, content: &str) -> String {
        let inline = self
            .inline_image
            .replace_all(content, |captures: &Captures<'_>| {
                let Some((prefix, path, suffix)) = captures
                    .get(1)
                    .zip(captures.get(2))
                    .zip(captures.get(4))
                    .map(|((prefix, path), suffix)| (prefix, path, suffix))
                else {
                    return captures
                        .get(0)
                        .map_or_else(String::new, |whole| whole.as_str().to_owned());
                };
                let replacement = self.cover_replacement(chapter_path, path.as_str());
                match replacement {
                    Some(replacement) => format!(
                        "{}{}{}{}",
                        prefix.as_str(),
                        replacement,
                        captures.get(3).map_or("", |title| title.as_str()),
                        suffix.as_str()
                    ),
                    None => captures
                        .get(0)
                        .map_or_else(String::new, |whole| whole.as_str().to_owned()),
                }
            });

        let reference =
            self.reference_definition
                .replace_all(inline.as_ref(), |captures: &Captures<'_>| {
                    let Some((prefix, path, trailing)) = captures
                        .get(1)
                        .zip(captures.get(2))
                        .zip(captures.get(4))
                        .map(|((prefix, path), trailing)| (prefix, path, trailing))
                    else {
                        return captures
                            .get(0)
                            .map_or_else(String::new, |whole| whole.as_str().to_owned());
                    };
                    let replacement = self.cover_replacement(chapter_path, path.as_str());
                    match replacement {
                        Some(replacement) => format!(
                            "{}{}{}{}",
                            prefix.as_str(),
                            replacement,
                            captures.get(3).map_or("", |title| title.as_str()),
                            trailing.as_str()
                        ),
                        None => captures
                            .get(0)
                            .map_or_else(String::new, |whole| whole.as_str().to_owned()),
                    }
                });

        self.html_image
            .replace_all(reference.as_ref(), |captures: &Captures<'_>| {
                let Some((prefix, path, suffix)) = captures
                    .get(1)
                    .zip(captures.get(2))
                    .zip(captures.get(3))
                    .map(|((prefix, path), suffix)| (prefix, path, suffix))
                else {
                    return captures
                        .get(0)
                        .map_or_else(String::new, |whole| whole.as_str().to_owned());
                };
                match self.cover_replacement(chapter_path, path.as_str()) {
                    Some(replacement) => {
                        format!("{}{}{}", prefix.as_str(), replacement, suffix.as_str())
                    }
                    None => captures
                        .get(0)
                        .map_or_else(String::new, |whole| whole.as_str().to_owned()),
                }
            })
            .into_owned()
    }

    fn cover_replacement(&self, chapter_path: &str, reference: &str) -> Option<String> {
        if !is_rewritable(reference) {
            return None;
        }

        let chapter_directory = posix_parent(chapter_path);
        let joined = if chapter_directory == "." {
            reference.to_owned()
        } else if chapter_directory == "/" {
            format!("/{reference}")
        } else {
            format!("{chapter_directory}/{reference}")
        };
        let normalized = posix_normalize(&joined).replace('\\', "/");
        (normalized == "images/cover-large.png").then(|| posix_with_cover_name(reference))
    }
}

/// Transforms a parsed mdBook preprocessor payload and returns only its book.
///
/// The input must be exactly `[context, book]`. Current `items` is preferred
/// whenever that key is present; otherwise legacy `sections` is used. Unknown
/// JSON values are retained.
///
/// # Errors
///
/// Returns [`Error::Shape`] for malformed selected structures,
/// [`Error::Regex`] if a built-in policy pattern cannot compile, or
/// [`Error::Json`] if the protocol's JSON payload cannot be parsed elsewhere.
pub fn preprocess(payload: Value) -> Result<Value, Error> {
    let Value::Array(values) = payload else {
        return Err(shape("$", "an array containing context and book"));
    };
    if values.len() != 2 {
        return Err(shape("$", "an array containing exactly two values"));
    }
    let mut values = values.into_iter();
    let _context = values.next();
    let Some(mut book) = values.next() else {
        return Err(shape("$", "an array containing context and book"));
    };
    if !book.is_object() {
        return Err(shape("$[1]", "a book object"));
    }

    let sections_key = if book
        .as_object()
        .is_some_and(|object| object.contains_key("items"))
    {
        "items"
    } else {
        "sections"
    };

    if let Some(sections) = book
        .as_object_mut()
        .and_then(|object| object.get_mut(sections_key))
    {
        let policy = CoverPolicy::new()?;
        rewrite_items(sections, &policy, &format!("$[1].{sections_key}"))?;
    }

    Ok(book)
}

/// Runs the binary stdin/stdout transform with validation buffered before
/// output begins.
///
/// The writer may still accept a prefix and then fail; this function does not
/// claim transactional recovery from an operating-system write failure.
///
/// # Errors
///
/// Returns [`Error::Io`] for stream failures, [`Error::Json`] for invalid or
/// unencodable JSON, or [`Error::Shape`] for malformed mdBook input.
pub fn run_preprocessor<R, W>(mut reader: R, mut writer: W) -> Result<(), Error>
where
    R: Read,
    W: Write,
{
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;
    let payload: Value = serde_json::from_slice(&bytes)?;
    let book = preprocess(payload)?;
    let output = serde_json::to_vec(&book)?;
    writer.write_all(&output)?;
    writer.flush()?;
    Ok(())
}

fn rewrite_items(items: &mut Value, policy: &CoverPolicy, location: &str) -> Result<(), Error> {
    let Some(items) = items.as_array_mut() else {
        return Err(shape(location, "an array of section values"));
    };

    for (index, item) in items.iter_mut().enumerate() {
        let item_location = format!("{location}[{index}]");
        let Some(section) = item.as_object_mut() else {
            continue;
        };
        let Some(chapter) = section.get_mut("Chapter") else {
            continue;
        };
        if chapter.is_null() {
            continue;
        }
        let Some(chapter) = chapter.as_object_mut() else {
            return Err(shape(
                &format!("{item_location}.Chapter"),
                "an object or null",
            ));
        };

        let chapter_path = match chapter.get("path") {
            None | Some(Value::Null) => None,
            Some(Value::String(path)) => Some(path.clone()),
            Some(_) => {
                return Err(shape(
                    &format!("{item_location}.Chapter.path"),
                    "a string or null",
                ));
            }
        };
        let content = match chapter.get("content") {
            None | Some(Value::Null) => None,
            Some(Value::String(content)) => Some(content.clone()),
            Some(_) => {
                return Err(shape(
                    &format!("{item_location}.Chapter.content"),
                    "a string or null",
                ));
            }
        };
        if let (Some(path), Some(content)) = (chapter_path, content)
            && !path.is_empty()
            && !content.is_empty()
        {
            chapter.insert(
                "content".to_owned(),
                Value::String(policy.rewrite_content(&path, &content)),
            );
        }

        match chapter.get_mut("sub_items") {
            None | Some(Value::Null) => {}
            Some(sub_items) => {
                rewrite_items(
                    sub_items,
                    policy,
                    &format!("{item_location}.Chapter.sub_items"),
                )?;
            }
        }
    }

    Ok(())
}

fn shape(location: &str, expected: &'static str) -> Error {
    Error::Shape {
        location: location.to_owned(),
        expected,
    }
}

fn is_rewritable(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with("http://")
        && !path.starts_with("https://")
        && !path.starts_with("//")
        && !path.starts_with("mailto:")
        && !path.starts_with("tel:")
        && !path.starts_with('#')
        && !path.starts_with("data:")
        && !path.starts_with("file:")
        && !path.starts_with('/')
}

fn posix_parent(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut components: Vec<&str> = path
        .split('/')
        .filter(|component| !component.is_empty() && *component != ".")
        .collect();
    components.pop();
    let joined = components.join("/");
    if absolute {
        if joined.is_empty() {
            "/".to_owned()
        } else {
            format!("/{joined}")
        }
    } else if joined.is_empty() {
        ".".to_owned()
    } else {
        joined
    }
}

fn posix_normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut components: Vec<&str> = Vec::new();
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                if components.last().is_some_and(|last| *last != "..") {
                    components.pop();
                } else if !absolute {
                    components.push(component);
                }
            }
            _ => components.push(component),
        }
    }

    let joined = components.join("/");
    if absolute {
        if joined.is_empty() {
            "/".to_owned()
        } else {
            format!("/{joined}")
        }
    } else if joined.is_empty() {
        ".".to_owned()
    } else {
        joined
    }
}

fn posix_with_cover_name(reference: &str) -> String {
    let mut components: Vec<&str> = reference
        .split('/')
        .filter(|component| !component.is_empty() && *component != ".")
        .collect();
    if let Some(name) = components.last_mut() {
        *name = "cover.png";
        components.join("/")
    } else {
        reference.to_owned()
    }
}
