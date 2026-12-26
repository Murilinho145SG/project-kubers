//! Java's way of printing an error and the ones that caused it.

use crate::frame::Frame;

/// One error of a chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Throwable {
    /// The class of the error, with dots.
    pub(crate) kind: String,
    pub(crate) message: String,
    pub(crate) frames: Vec<Frame>,
}

impl Throwable {
    /// Reads `java.lang.Error: message`, or `None` when it is something else.
    pub(crate) fn headline(text: &str) -> Option<Self> {
        let text = text.trim();
        let (kind, message) = text
            .split_once(": ")
            .unwrap_or((text.trim_end_matches(':'), ""));
        let is_class = kind.contains('.')
            && kind.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .chars()
                        .all(|character| character.is_alphanumeric() || "_$".contains(character))
            });
        is_class.then(|| Self {
            kind: kind.to_owned(),
            message: message.to_owned(),
            frames: Vec::new(),
        })
    }

    /// The error's class without its package.
    pub(crate) fn short_kind(&self) -> &str {
        self.kind.rsplit(['.', '$']).next().unwrap_or(&self.kind)
    }

    /// Reads a whole chain, from the error thrown last to its first cause.
    pub(crate) fn parse_chain(text: &str) -> Vec<Self> {
        let mut chain: Vec<Self> = Vec::new();
        // Side errors say nothing of the cause. They come before it, set
        // further in than the error they belong to.
        let mut aside = None;
        for line in text.lines() {
            let trimmed = line.trim();
            if aside.is_some_and(|depth| indent(line) >= depth) {
                continue;
            }
            aside = trimmed.starts_with("Suppressed: ").then(|| indent(line));
            if aside.is_some() {
                continue;
            }
            let headline = match trimmed.strip_prefix("Caused by: ") {
                Some(cause) => Self::headline(cause),
                None if chain.is_empty() => Self::headline(trimmed),
                None => None,
            };
            if let Some(headline) = headline {
                chain.push(headline);
            } else if let Some(current) = chain.last_mut() {
                match Frame::parse(line) {
                    Some(frame) => current.frames.push(frame),
                    // Messages may go on for several lines.
                    None if current.frames.is_empty() => {
                        current.message.push('\n');
                        current.message.push_str(line);
                    }
                    None => {}
                }
            }
        }
        for each in &mut chain {
            each.message.truncate(each.message.trim_end().len());
        }
        chain
    }
}

/// How far in a line is set.
pub(crate) fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches('\t').len()
}
