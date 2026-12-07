//! Minimal HTML → styled-segment converter for dictionary articles.
//! Handles the small subset of markup GoldenDict-generated articles use:
//! b/strong, i/em, u, br, div, p, span (class/style), font, a[href],
//! img (placeholder), table (row/cell breaks). Entities are decoded.

use egui::Color32;
use silverdict_core::htmlescape;

#[derive(Debug, Clone, PartialEq)]
pub struct RichSeg {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub color: Option<Color32>,
    pub link: Option<String>,
}

impl Default for RichSeg {
    fn default() -> Self {
        Self { text: String::new(), bold: false, italic: false, color: None, link: None }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Seg {
    Text(RichSeg),
    /// Embedded image; payload is the resource filename (e.g. "bres://pic.png").
    Image(String),
    /// Paragraph/line break.
    Break,
}

fn named_color(name: &str) -> Option<Color32> {
    Some(match name.to_ascii_lowercase().as_str() {
        "black" => Color32::BLACK,
        "gray" | "grey" => Color32::GRAY,
        "silver" => Color32::from_gray(192),
        "maroon" => Color32::from_rgb(128, 0, 0),
        "red" => Color32::from_rgb(220, 40, 40),
        "orange" => Color32::from_rgb(230, 130, 20),
        "olive" => Color32::from_rgb(128, 128, 0),
        "yellow" => Color32::YELLOW,
        "green" => Color32::from_rgb(30, 140, 30),
        "teal" => Color32::from_rgb(0, 128, 128),
        "lime" => Color32::from_rgb(0, 200, 0),
        "navy" => Color32::from_rgb(0, 0, 128),
        "blue" => Color32::from_rgb(30, 90, 220),
        "purple" => Color32::from_rgb(128, 0, 128),
        "fuchsia" | "magenta" => Color32::from_rgb(220, 0, 220),
        "aqua" | "cyan" => Color32::from_rgb(0, 200, 220),
        "white" => Color32::WHITE,
        "brown" => Color32::from_rgb(139, 90, 43),
        _ => return None,
    })
}

fn parse_color(value: &str) -> Option<Color32> {
    let v = value.trim().trim_matches(|c| c == '"' || c == '\'');
    if let Some(hex) = v.strip_prefix('#') {
        return match hex.len() {
            3 => {
                let b = |i: usize| u8::from_str_radix(&hex[i..i + 1].repeat(2), 16).ok();
                Some(Color32::from_rgb(b(0)?, b(1)?, b(2)?))
            }
            6 => {
                let n = u32::from_str_radix(hex, 16).ok()?;
                Some(Color32::from_rgb(((n >> 16) & 0xff) as u8, ((n >> 8) & 0xff) as u8, (n & 0xff) as u8))
            }
            _ => None,
        };
    }
    if let Some(rgb) = v.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<u8> = rgb.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        if parts.len() == 3 {
            return Some(Color32::from_rgb(parts[0], parts[1], parts[2]));
        }
    }
    named_color(v)
}

/// Extracts attribute value, e.g. `href="..."` from a raw tag body.
fn attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let needle = key.to_ascii_lowercase();
    let lower = tag.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(pos) = lower[search_from..].find(&needle) {
        let abs = search_from + pos;
        let before = abs.checked_sub(1).map(|i| lower.as_bytes()[i]);
        if before.map(|b| b == b'-' || b.is_ascii_alphanumeric()).unwrap_or(false) {
            search_from = abs + needle.len();
            continue;
        }
        let after = &tag[abs + needle.len()..];
        let after = after.trim_start();
        if !after.starts_with('=') {
            return None;
        }
        let value = after[1..].trim_start();
        return Some(if let Some(rest) = value.strip_prefix('"') {
            rest.split('"').next()
        } else if let Some(rest) = value.strip_prefix('\'') {
            rest.split('\'').next()
        } else {
            Some(value.split_whitespace().next().unwrap_or(""))
        }?);
    }
    None
}

fn tag_name(tag: &str) -> (String, bool) {
    let trimmed = tag.trim();
    let closing = trimmed.starts_with('/');
    let body = trimmed.trim_start_matches('/').trim_start();
    let end = body.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(body.len());
    (body[..end].to_ascii_lowercase(), closing)
}

/// style="color: red; font-weight: bold" → (color, bold, italic)
fn parse_style(style: &str) -> (Option<Color32>, Option<bool>, Option<bool>) {
    let mut color = None;
    let mut bold = None;
    let mut italic = None;
    for declaration in style.split(';') {
        let Some((property, value)) = declaration.split_once(':') else { continue };
        match property.trim().to_ascii_lowercase().as_str() {
            "color" => color = parse_color(value),
            "font-weight" => {
                let v = value.trim();
                bold = Some(v == "bold" || v == "bolder" || v.parse::<u32>().map(|n| n >= 600).unwrap_or(false));
            }
            "font-style" => italic = Some(value.trim().eq_ignore_ascii_case("italic")),
            _ => {}
        }
    }
    (color, bold, italic)
}

pub fn parse_article(html: &str) -> Vec<Seg> {
    let mut out = Vec::new();
    let mut state = RichSeg::default();
    let mut rest = html;

    let push_text = |text: &str, state: &RichSeg, out: &mut Vec<Seg>| {
        if text.is_empty() {
            return;
        }
        let mut seg = state.clone();
        seg.text = htmlescape::decode_entities(text);
        if !seg.text.is_empty() {
            out.push(Seg::Text(seg));
        }
    };

    while let Some(lt) = rest.find('<') {
        push_text(&rest[..lt], &state, &mut out);
        let after = &rest[lt..];
        match after.find('>') {
            Some(gt) => {
                let tag_body = &after[1..gt];
                apply_tag(tag_body, &mut state, &mut out);
                rest = &after[gt + 1..];
            }
            None => {
                push_text(after, &state, &mut out);
                rest = "";
            }
        }
    }
    push_text(rest, &state, &mut out);
    out
}

fn apply_tag(tag_body: &str, state: &mut RichSeg, out: &mut Vec<Seg>) {
    let body = tag_body.trim();
    let (name, closing) = tag_name(body);

    if !closing && body.ends_with('/') {
        // self-closing, e.g. <br/>
        if name == "br" || name == "hr" {
            out.push(Seg::Break);
        }
        return;
    }

    match name.as_str() {
        "b" | "strong" => state.bold = !closing,
        "i" | "em" => state.italic = !closing,
        "br" | "hr" => {
            if !closing {
                out.push(Seg::Break);
            }
        }
        "div" | "p" | "tr" | "li" | "table" | "ul" | "ol" | "dl" => {
            if closing {
                out.push(Seg::Break);
            }
        }
        "td" | "th" => {
            if !closing {
                push_plain(out, state, "│ ");
            } else {
                push_plain(out, state, " ");
            }
        }
        "img" => {
            if !closing {
                match attr(tag_body, "src") {
                    Some(src) => out.push(Seg::Image(src.to_string())),
                    None => {
                        let note = attr(tag_body, "alt")
                            .map(|alt| format!("[image: {alt}]"))
                            .unwrap_or_else(|| "[image]".to_string());
                        push_plain(out, state, &note);
                    }
                }
            }
        }
        "a" => {
            if closing {
                state.link = None;
            } else if let Some(href) = attr(tag_body, "href") {
                state.link = Some(href.to_string());
            }
        }
        "font" => {
            if closing {
                state.color = None;
            } else if let Some(color) = attr(tag_body, "color") {
                state.color = parse_color(color);
            }
        }
        "span" => {
            if closing {
                // Best-effort reset; real nesting is rare in dictionary markup.
                state.color = None;
                state.bold = false;
                state.italic = false;
            } else {
                if let Some(style) = attr(tag_body, "style") {
                    let (color, bold, italic) = parse_style(style);
                    if let Some(c) = color {
                        state.color = Some(c);
                    }
                    if let Some(b) = bold {
                        state.bold = b;
                    }
                    if let Some(i) = italic {
                        state.italic = i;
                    }
                }
                if let Some(class) = attr(tag_body, "class") {
                    if class.contains("phonetic") {
                        state.color = Some(Color32::from_gray(110));
                        state.italic = true;
                    }
                }
            }
        }
        _ => {}
    }
}

fn push_plain(out: &mut Vec<Seg>, state: &RichSeg, text: &str) {
    let mut seg = state.clone();
    seg.text = text.to_string();
    out.push(Seg::Text(seg));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(segs: &[Seg]) -> Vec<String> {
        segs.iter()
            .filter_map(|s| match s {
                Seg::Text(t) => Some(t.text.clone()),
                Seg::Break | Seg::Image(_) => None,
            })
            .collect()
    }

    #[test]
    fn bold_and_entities() {
        let segs = parse_article("<div>a <b>bold</b> &amp; ok</div>");
        assert_eq!(segs, vec![
            Seg::Text(RichSeg { text: "a ".into(), ..Default::default() }),
            Seg::Text(RichSeg { text: "bold".into(), bold: true, ..Default::default() }),
            Seg::Text(RichSeg { text: " & ok".into(), ..Default::default() }),
            Seg::Break,
        ]);
    }

    #[test]
    fn font_color_and_link() {
        let segs = parse_article(r#"<font color="red">x</font><a href="gdlookup://localhost/y">y</a>"#);
        let joined: String = texts(&segs).concat();
        assert_eq!(joined, "xy");
        let red = segs.iter().find_map(|s| match s {
            Seg::Text(t) if t.text == "x" => t.color,
            _ => None,
        });
        assert_eq!(red, Some(Color32::from_rgb(220, 40, 40)));
        let link = segs.iter().find_map(|s| match s {
            Seg::Text(t) if t.text == "y" => t.link.clone(),
            _ => None,
        });
        assert_eq!(link.as_deref(), Some("gdlookup://localhost/y"));
    }

    #[test]
    fn style_span() {
        let segs = parse_article(r#"<span style="color: #123456; font-weight: bold">z</span>"#);
        match &segs[0] {
            Seg::Text(t) => {
                assert_eq!(t.color, Some(Color32::from_rgb(0x12, 0x34, 0x56)));
                assert!(t.bold);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}

#[cfg(test)]
mod img_tests {
    use super::*;

    #[test]
    fn bres_image_becomes_segment() {
        let segs = parse_article(r#"<h3>apple</h3><div class="bgl"><img src="bres://9B74BD17.jpg"></div>"#);
        let imgs: Vec<&str> = segs.iter().filter_map(|s| match s {
            Seg::Image(src) => Some(src.as_str()),
            _ => None,
        }).collect();
        assert_eq!(imgs, vec!["bres://9B74BD17.jpg"], "segs: {segs:?}");
    }
}

#[cfg(test)]
mod img_tests2 {
    use super::*;
    #[test]
    fn bgl_article_yields_image() {
        let html = r#"<h3>apple</h3><div class="bgl"><img src="bres://9B74BD17.jpg"></div>"#;
        let segs = parse_article(html);
        let imgs: Vec<&str> = segs.iter().filter_map(|s| match s { Seg::Image(i) => Some(i.as_str()), _ => None }).collect();
        assert_eq!(imgs.len(), 1, "segs={segs:?}");
    }
}
