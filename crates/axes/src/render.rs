//! Rendering an expansion's words as one line of shell syntax or of JSON.

use std::borrow::Cow;

use thiserror::Error;

/// A word that cannot be written as shell syntax, such as one containing NUL.
#[derive(Clone, Debug, Eq, PartialEq, Error)]
#[non_exhaustive]
#[error("argument cannot be represented in shell syntax: {0:?}")]
pub struct Unquotable(String);

/// Renders words as shell syntax that preserves argument boundaries.
pub fn shell(words: &[String]) -> Result<String, Unquotable> {
    words
        .iter()
        .map(|word| {
            shlex::try_quote(word)
                .map(Cow::into_owned)
                .map_err(|_| Unquotable(word.clone()))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|parts| parts.join(" "))
}

/// Renders words as one JSON array of strings. JSON escapes every control
/// character, so the result never contains a newline.
pub fn json(words: &[String]) -> String {
    serde_json::to_string(words).expect("a slice of strings serializes to JSON")
}
