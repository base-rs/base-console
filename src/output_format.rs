// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

/// The representation written by the console.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OutputFormat {
    /// Text for a terminal, JSON for a redirected stream or custom writer,
    /// unless the `CONSOLE_OUTPUT` environment variable is `text` or `json`.
    #[default]
    Auto,
    /// Human-readable text, including indented causes and captured diagnostics.
    Text,
    /// One structured JSON object per line, as described in the [crate output contract](crate#output).
    Json,
}

impl OutputFormat {
    /// The format to write, given whether the destination is a terminal and
    /// the value of `CONSOLE_OUTPUT`, which overrides automatic selection
    /// when it is `text` or `json` and is otherwise ignored.
    pub(crate) fn resolve(self, terminal: bool, configured: Option<&str>) -> Self {
        match (self, configured) {
            (Self::Auto, Some("text")) => Self::Text,
            (Self::Auto, Some("json")) => Self::Json,
            (Self::Auto, _) if terminal => Self::Text,
            (Self::Auto, _) => Self::Json,
            (format, _) => format,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OutputFormat::*;

    #[test]
    fn automatic_selection_tracks_the_destination_and_explicit_formats_win() {
        assert_eq!(Auto.resolve(true, None), Text);
        assert_eq!(Auto.resolve(false, None), Json);
        for terminal in [true, false] {
            assert_eq!(Text.resolve(terminal, None), Text);
            assert_eq!(Json.resolve(terminal, None), Json);
            // `CONSOLE_OUTPUT` overrides automatic selection only.
            assert_eq!(Auto.resolve(terminal, Some("json")), Json);
            assert_eq!(Auto.resolve(terminal, Some("text")), Text);
            assert_eq!(Text.resolve(terminal, Some("json")), Text);
            assert_eq!(Json.resolve(terminal, Some("text")), Json);
        }
        assert_eq!(Auto.resolve(true, Some("xml")), Text);
        assert_eq!(Auto.resolve(false, Some("")), Json);
    }
}
