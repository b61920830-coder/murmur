use tinyasr::Word;

/// Formats TinyASR words into clean, readable text.
///
/// Handles:
/// - `w.join` (no leading space before punctuation or joined syllables/characters)
/// - `tinypar` paragraph/line-break prefixes (`\n\n` or `\n`)
/// - When `preserve_paragraphs` is false (short single-utterance dictation),
///   collapses paragraph breaks into spaces so pasted dictation stays clean.
pub fn format_words(words: &[Word], preserve_paragraphs: bool) -> String {
    let mut out = String::new();
    for w in words {
        let starts_para = w.text.starts_with("\n\n");
        let starts_newline = !starts_para && w.text.starts_with('\n');
        let cleaned = w.text.trim_matches(|c| c == '\n' || c == '\r');
        if cleaned.is_empty() {
            continue;
        }
        if !out.is_empty() {
            if preserve_paragraphs && starts_para {
                if !out.ends_with("\n\n") {
                    out.push_str("\n\n");
                }
            } else if preserve_paragraphs && starts_newline {
                if !out.ends_with('\n') {
                    out.push('\n');
                }
            } else if !w.join && !out.ends_with('\n') && !out.ends_with(' ') {
                out.push(' ');
            }
        }
        out.push_str(cleaned);
    }
    out.trim().to_string()
}

/// Joins committed text with live partial text (`open` + `tail`) for smooth display.
pub fn join_live_text(committed: &str, open: &[Word], tail: &[Word]) -> String {
    let mut partial_words = Vec::with_capacity(open.len() + tail.len());
    partial_words.extend_from_slice(open);
    partial_words.extend_from_slice(tail);
    let partial = format_words(&partial_words, false);

    match (committed.trim().is_empty(), partial.is_empty()) {
        (true, true) => String::new(),
        (true, false) => partial,
        (false, true) => committed.trim().to_string(),
        (false, false) => {
            if committed.ends_with('\n') || committed.ends_with(' ') {
                format!("{}{}", committed, partial)
            } else {
                format!("{} {}", committed.trim_end(), partial)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, join: bool) -> Word {
        Word {
            text: text.to_string(),
            start: 0.0,
            end: 0.5,
            join,
        }
    }

    #[test]
    fn formats_words_with_join_and_paragraphs() {
        let words = vec![
            word("Hello", false),
            word("world", false),
            word(",", true),
            word("this", false),
            word("is", false),
            word("Murmur.", false),
            word("\n\nSecond", false),
            word("paragraph.", false),
        ];
        assert_eq!(
            format_words(&words, true),
            "Hello world, this is Murmur.\n\nSecond paragraph."
        );
        assert_eq!(
            format_words(&words, false),
            "Hello world, this is Murmur. Second paragraph."
        );
    }

    #[test]
    fn joins_committed_and_partial() {
        let open = vec![word("testing", false), word("live", false)];
        let tail = vec![word("speech", false)];
        assert_eq!(join_live_text("First sentence.", &open, &tail), "First sentence. testing live speech");
        assert_eq!(join_live_text("", &open, &tail), "testing live speech");
    }
}
