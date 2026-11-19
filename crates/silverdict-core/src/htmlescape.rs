//! HTML escaping helpers, ported from `htmlescape.cc`.
//!
//! `unescape` converts HTML to plain text (tags stripped, entities
//! decoded). The Qt original used `QTextDocumentFragment`; this port
//! implements a small dedicated stripper instead.

/// Escapes `&`, `<`, `>` and `"`.
pub fn escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// Converts preformatted text to HTML paragraphs, mirroring `preformat()`.
/// Line feeds become `</div><div>` blocks and leading spaces become `&nbsp;`.
pub fn preformat(input: &str, base_right_to_left: bool) -> String {
    let escaped = escape(input);
    let mut result = String::with_capacity(escaped.len() + 32);
    let mut line = String::with_capacity(escaped.len());
    let mut leading = true;

    let mut flush = |line: &mut String| {
        result.push_str("<div>");
        if base_right_to_left {
            result.push_str(r#"<span dir="rtl">"#);
        }
        result.push_str(line);
        if base_right_to_left {
            result.push_str("</span>");
        }
        result.push_str("</div>");
        line.clear();
    };

    for c in escaped.chars() {
        if leading {
            match c {
                ' ' => {
                    line.push_str("&nbsp;");
                    continue;
                }
                '\t' => {
                    line.push_str("&nbsp;&nbsp;&nbsp;&nbsp;");
                    continue;
                }
                _ => {}
            }
        }
        if c == '\n' {
            flush(&mut line);
            leading = true;
            continue;
        }
        if c == '\r' {
            continue;
        }
        line.push(c);
        leading = false;
    }

    if !line.is_empty() {
        flush(&mut line);
    }
    result
}

/// Escapes a string for inclusion inside a single- or double-quoted JS string.
pub fn escape_for_javascript(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for c in input.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

/// Decodes the common named and numeric HTML entities.
pub fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp..];
        match after.find(';') {
            Some(semi) if semi <= 12 && !after[1..semi].contains('&') => {
                let entity = &after[1..semi];
                match decode_entity(entity) {
                    Some(s) => out.push_str(&s),
                    None => {
                        out.push('&');
                        out.push_str(entity);
                        out.push(';');
                    }
                }
                rest = &after[semi + 1..];
            }
            _ => {
                out.push('&');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn decode_entity(entity: &str) -> Option<String> {
    let named = |s: &str| -> Option<&'static str> {
        Some(match s {
            "amp" => "&",
            "lt" => "<",
            "gt" => ">",
            "quot" => "\"",
            "apos" => "'",
            "nbsp" => "\u{a0}",
            "ensp" => "\u{2002}",
            "emsp" => "\u{2003}",
            "copy" => "©",
            "reg" => "®",
            "trade" => "™",
            "mdash" => "—",
            "ndash" => "–",
            "hellip" => "…",
            "laquo" => "«",
            "raquo" => "»",
            "ldquo" => "“",
            "rdquo" => "”",
            "lsquo" => "‘",
            "rsquo" => "’",
            _ => return None,
        })
    };
    if let Some(n) = entity.strip_prefix('#') {
        let (radix, digits) = match n.strip_prefix('x').or_else(|| n.strip_prefix('X')) {
            Some(hex) => (16, hex),
            None => (10, n),
        };
        let cp = u32::from_str_radix(digits, radix).ok()?;
        return char::from_u32(cp).map(|c| c.to_string());
    }
    named(entity).map(|s| s.to_string())
}

/// Tag-stripping HTML to plain-text conversion. Block-level tags produce
/// line breaks, everything else is removed, entities are decoded.
pub fn unescape(input: &str) -> String {
    if !input.contains('<') && !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        match rest[lt..].find('>') {
            Some(gt) => {
                let tag = &rest[lt..lt + gt + 1];
                if is_block_break_tag(tag) {
                    out.push('\n');
                }
                rest = &rest[lt + gt + 1..];
            }
            None => {
                out.push('<');
                rest = &rest[lt + 1..];
            }
        }
    }
    out.push_str(rest);
    let decoded = decode_entities(&out);
    // Collapse 3+ consecutive newlines and trailing spaces per line,
    // like a reasonable plain-text renderer.
    let mut result = String::with_capacity(decoded.len());
    let mut blank_run = 0;
    for line in decoded.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            blank_run += 1;
            if blank_run > 1 || result.is_empty() {
                continue;
            }
        } else {
            blank_run = 0;
        }
        result.push_str(trimmed);
        result.push('\n');
    }
    result.trim_end().to_string()
}

fn is_block_break_tag(tag: &str) -> bool {
    let lower = tag.to_ascii_lowercase();
    ["<div", "<p", "<br", "<li", "<tr", "</div", "</p", "</li", "</tr", "</table", "<hr"]
        .iter()
        .any(|p| lower.starts_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_basic() {
        assert_eq!(escape("<a href=\"x\">&</a>"), "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;");
    }

    #[test]
    fn unescape_strips_tags() {
        assert_eq!(unescape("<div>Hello <b>world</b></div>").as_str(), "Hello world");
        assert_eq!(unescape("&lt;tag&gt; &amp; more"), "<tag> & more");
    }

    #[test]
    fn js_escape() {
        assert_eq!(escape_for_javascript("a\"b\nc"), "a\\\"b\\nc");
    }
}
