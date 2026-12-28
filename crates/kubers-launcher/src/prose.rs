//! What authors write about their mods. It comes as a page of HTML that may
//! hold anything, of which the window shows words, pictures and links.

/// Tags whose content is not for reading.
const UNREAD: [&str; 7] = [
    "script", "style", "iframe", "title", "video", "svg", "template",
];

/// A piece of a text, from the top down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Block {
    Line,
    Text { kind: Kind, parts: Vec<Part> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kind {
    Plain,
    /// From 1, the largest, to 6.
    Heading(u8),
    /// One of a list, that many lists deep.
    Item {
        depth: u8,
        mark: String,
    },
    /// Text whose spaces count.
    Code,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) what: Piece,
    /// Where a click on it leads.
    pub(crate) link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Piece {
    Words {
        text: String,
        is_strong: bool,
        is_slanted: bool,
        is_code: bool,
    },
    Picture {
        address: String,
        /// What it shows, for when it cannot be had.
        about: String,
        /// How wide the author wants it.
        width: Option<u16>,
    },
    Break,
}

/// Reads a page. Whatever is wrong with it, the rest is still shown.
pub(crate) fn read(html: &str) -> Vec<Block> {
    let mut reader = Reader::default();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        reader.text(&rest[..at]);
        rest = &rest[at..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, rest)| rest);
            continue;
        }
        let is_tag =
            rest[1..].starts_with(|next: char| next.is_ascii_alphabetic() || "/!".contains(next));
        let Some(end) = end_of_tag(rest).filter(|_| is_tag) else {
            // Someone meant "less than".
            reader.text("<");
            rest = &rest[1..];
            continue;
        };
        let tag = Tag::new(&rest[1..end]);
        rest = &rest[end + 1..];
        if !tag.closes && UNREAD.contains(&tag.name.as_str()) {
            rest = after(rest, &tag.name);
            continue;
        }
        reader.tag(&tag);
    }
    reader.text(rest);
    reader.finish(Kind::Plain);
    reader.blocks
}

/// Where a tag that begins a text ends, passing over what is in quotes.
fn end_of_tag(text: &str) -> Option<usize> {
    let mut quote = None;
    for (at, letter) in text.char_indices() {
        match (quote, letter) {
            (None, '>') => return Some(at),
            (None, '"' | '\'') => quote = Some(letter),
            (Some(open), _) if open == letter => quote = None,
            _ => {}
        }
    }
    None
}

/// What comes after the end of a tag's content.
fn after<'a>(text: &'a str, name: &str) -> &'a str {
    let end = text.match_indices("</").find(|(at, _)| {
        let own = text.as_bytes().get(at + 2..at + 2 + name.len());
        own.is_some_and(|own| own.eq_ignore_ascii_case(name.as_bytes()))
    });
    let rest = end.map_or("", |(at, _)| &text[at..]);
    rest.split_once('>').map_or("", |(_, rest)| rest)
}

struct Tag {
    name: String,
    closes: bool,
    attributes: Vec<(String, String)>,
}

impl Tag {
    fn new(text: &str) -> Self {
        let closes = text.starts_with('/');
        let text = text.trim_start_matches('/');
        let end = text.find(|letter: char| letter.is_whitespace() || letter == '/');
        let (name, mut rest) = text.split_at(end.unwrap_or(text.len()));
        let mut attributes = Vec::new();
        while let Some((key, after)) = rest.split_once('=') {
            let after = after.trim_start();
            let quote = after.chars().next().filter(|first| "\"'".contains(*first));
            let (value, after) = match quote {
                Some(quote) => after[1..].split_once(quote).unwrap_or((&after[1..], "")),
                None => after.split_once(char::is_whitespace).unwrap_or((after, "")),
            };
            // Attributes without a value may stand before this one.
            let key = key.split_whitespace().last().unwrap_or_default();
            attributes.push((key.to_ascii_lowercase(), unescape(value)));
            rest = after;
        }
        Self {
            name: name.to_ascii_lowercase(),
            closes,
            attributes,
        }
    }

    fn get(&self, name: &str) -> Option<&str> {
        let mut own = self.attributes.iter().filter(|(key, _)| key == name);
        own.next().map(|(_, value)| value.as_str())
    }

    /// An address on the internet that it names. No other is ever opened.
    fn address(&self, name: &str) -> Option<String> {
        let address = self.get(name)?.trim();
        let is_online = address.starts_with("https://") || address.starts_with("http://");
        is_online.then(|| address.to_owned())
    }
}

#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    parts: Vec<Part>,
    strong: u32,
    slanted: u32,
    code: u32,
    /// How deep it is in text whose spaces count.
    solid: u32,
    link: Option<String>,
    /// The lists around it, and the next number where they have some.
    lists: Vec<Option<u32>>,
    /// The mark of an item that has nothing yet.
    mark: Option<String>,
}

impl Reader {
    fn text(&mut self, text: &str) {
        let mut text = unescape(text);
        if self.solid == 0 {
            let is_open = matches!(self.parts.last(), Some(Part { what: Piece::Words { text, .. }, .. })
                if !text.ends_with(' '))
                || matches!(
                    self.parts.last(),
                    Some(Part {
                        what: Piece::Picture { .. },
                        ..
                    })
                );
            let has_space = |edge: Option<char>| edge.is_some_and(char::is_whitespace);
            let (before, behind) = (
                has_space(text.chars().next()),
                has_space(text.chars().last()),
            );
            let words: Vec<_> = text.split_whitespace().collect();
            let mut joined = words.join(" ");
            if before && is_open {
                joined.insert(0, ' ');
            }
            if behind && !words.is_empty() {
                joined.push(' ');
            }
            text = joined;
        }
        if text.is_empty() {
            return;
        }
        self.add(Piece::Words {
            text,
            is_strong: self.strong > 0,
            is_slanted: self.slanted > 0,
            is_code: self.code > 0 || self.solid > 0,
        });
    }

    fn add(&mut self, what: Piece) {
        let link = self.link.clone();
        self.parts.push(Part { what, link });
    }

    /// Ends the text so far.
    fn finish(&mut self, kind: Kind) {
        let is_blank = |part: &Part| match &part.what {
            Piece::Words { text, .. } => text.trim().is_empty(),
            Piece::Picture { .. } => false,
            Piece::Break => true,
        };
        while self.parts.last().is_some_and(is_blank) {
            self.parts.pop();
        }
        let start = self.parts.iter().take_while(|part| is_blank(part)).count();
        let parts = self.parts.split_off(start);
        self.parts.clear();
        if parts.is_empty() {
            return;
        }
        let mark = self.mark.take();
        let depth = u8::try_from(self.lists.len()).unwrap_or(u8::MAX);
        let kind = match kind {
            Kind::Plain if depth > 0 => Kind::Item {
                depth,
                // Only the first text of an item has its mark.
                mark: mark.unwrap_or_default(),
            },
            kind => kind,
        };
        self.blocks.push(Block::Text { kind, parts });
    }

    fn tag(&mut self, tag: &Tag) {
        let count = |depth: &mut u32| {
            *depth = if tag.closes {
                depth.saturating_sub(1)
            } else {
                *depth + 1
            };
        };
        match tag.name.as_str() {
            "b" | "strong" | "th" => count(&mut self.strong),
            "i" | "em" | "cite" => count(&mut self.slanted),
            "code" | "kbd" | "samp" => count(&mut self.code),
            "a" => self.link = tag.address("href").filter(|_| !tag.closes),
            "br" => self.add(Piece::Break),
            "img" => {
                if let Some(address) = tag.address("src") {
                    self.add(Piece::Picture {
                        address,
                        about: tag.get("alt").unwrap_or_default().trim().to_owned(),
                        width: tag
                            .get("width")
                            .and_then(|width| width.trim_end_matches("px").parse().ok()),
                    });
                }
            }
            "hr" => {
                self.finish(Kind::Plain);
                self.blocks.push(Block::Line);
            }
            "pre" => {
                self.finish(if tag.closes { Kind::Code } else { Kind::Plain });
                count(&mut self.solid);
            }
            "ul" | "ol" => {
                self.finish(Kind::Plain);
                if tag.closes {
                    self.lists.pop();
                } else {
                    let first = tag.get("start").and_then(|start| start.parse().ok());
                    self.lists
                        .push((tag.name == "ol").then_some(first.unwrap_or(1)));
                }
            }
            "li" => {
                self.finish(Kind::Plain);
                self.mark = None;
                if !tag.closes {
                    self.mark = Some(match self.lists.last_mut() {
                        Some(Some(number)) => {
                            let mark = format!("{number}.");
                            *number = number.saturating_add(1);
                            mark
                        }
                        _ => "•".to_owned(),
                    });
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let size = tag.name.as_bytes()[1] - b'0';
                self.finish(if tag.closes {
                    Kind::Heading(size)
                } else {
                    Kind::Plain
                });
            }
            "p" | "div" | "center" | "blockquote" | "table" | "tr" | "details" | "summary"
            | "section" | "figure" | "figcaption" | "dl" | "dt" | "dd" => self.finish(Kind::Plain),
            // Cells of a row stand beside each other.
            "td" if tag.closes => self.text(" "),
            _ => {}
        }
        if tag.name == "th" && tag.closes {
            self.text(" ");
        }
    }
}

/// Puts the letters in place that HTML has a name or a number for.
fn unescape(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        plain.push_str(&rest[..at]);
        rest = &rest[at..];
        // The longest name that is known here has six letters.
        let end = rest.bytes().take(12).position(|byte| byte == b';');
        let letter = end.and_then(|end| named(&rest[1..end]));
        if let (Some(end), Some(letter)) = (end, letter) {
            plain.push(letter);
            rest = &rest[end + 1..];
        } else {
            plain.push('&');
            rest = &rest[1..];
        }
    }
    plain.push_str(rest);
    plain
}

fn named(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let hex = number.strip_prefix(['x', 'X']);
        let code = hex.map_or_else(|| number.parse(), |hex| u32::from_str_radix(hex, 16));
        return char::from_u32(code.ok()?);
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "apos" | "rsquo" | "lsquo" => '\'',
        "quot" | "ldquo" | "rdquo" => '"',
        "nbsp" => '\u{a0}',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "bull" => '•',
        "middot" => '·',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "times" => '×',
        "rarr" => '→',
        "larr" => '←',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts with their kinds, pictures as their address in brackets.
    fn shown(html: &str) -> Vec<(Kind, String)> {
        let texts = read(html).into_iter().filter_map(|block| match block {
            Block::Text { kind, parts } => Some((kind, parts)),
            Block::Line => None,
        });
        let words = |parts: Vec<Part>| {
            let words = parts.into_iter().map(|part| match part.what {
                Piece::Words { text, .. } => text,
                Piece::Picture { address, .. } => format!("[{address}]"),
                Piece::Break => "\n".into(),
            });
            words.collect::<String>()
        };
        texts.map(|(kind, parts)| (kind, words(parts))).collect()
    }

    fn item(depth: u8, mark: &str) -> Kind {
        Kind::Item {
            depth,
            mark: mark.into(),
        }
    }

    #[test]
    fn pages_are_taken_apart_into_texts() {
        let html = "<h2>Uses</h2>\n<p>Adds <b>many</b>\n things &amp; more<br>here</p><hr>\
            <ul><li>one<ol><li>deep</li><li>er</li></ol></li>\n<li><p>two</p></li></ul>\
            <pre><code>a  b\nc</code></pre>";
        let expected = [
            (Kind::Heading(2), "Uses"),
            (Kind::Plain, "Adds many things & more\nhere"),
            (item(1, "•"), "one"),
            (item(2, "1."), "deep"),
            (item(2, "2."), "er"),
            (item(1, "•"), "two"),
            (Kind::Code, "a  b\nc"),
        ];
        let expected = expected.map(|(kind, text)| (kind, text.to_owned()));
        assert_eq!(shown(html), expected);
        assert!(read(html).contains(&Block::Line));
    }

    #[test]
    fn only_addresses_on_the_internet_are_links() {
        let html = "<a href='https://a.b/?c=1&amp;d'>in</a><a href=\"file:///etc\">out</a>\
            <a href='javascript:x'><img src='https://a.b/c.png' alt='C' width=\"40px\"></a>\
            <img src='/local.png'>";
        let blocks = read(html);
        let [Block::Text { parts, .. }] = &blocks[..] else {
            panic!("{blocks:?}");
        };
        let links: Vec<_> = parts.iter().map(|part| part.link.as_deref()).collect();
        assert_eq!(links, [Some("https://a.b/?c=1&d"), None, None]);
        let picture = Piece::Picture {
            address: "https://a.b/c.png".into(),
            about: "C".into(),
            width: Some(40),
        };
        assert_eq!(parts[2].what, picture);
    }

    #[test]
    fn broken_pages_still_show_their_words() {
        for (html, text) in [
            ("a < b & c", "a < b & c"),
            ("<b>open", "open"),
            ("</ul></li></b>x", "x"),
            ("x<a href='", "x<a href='"),
            ("<script>if (a < b) {}</SCRIPT>x", "x"),
            ("x<style>never closed", "x"),
            ("x<!-- never closed", "x"),
            ("&#xe3;&#99999999;&ã;", "ã&#99999999;&ã;"),
            ("é<ã>", "é<ã>"),
        ] {
            assert_eq!(shown(html), [(Kind::Plain, text.to_owned())], "{html}");
        }
        assert_eq!(read(""), []);
    }
}
