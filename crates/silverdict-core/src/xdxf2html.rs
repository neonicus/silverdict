//! XDXF → HTML conversion (used for StarDict 'x' entries),
//! ported from `xdxf2html.cc`. Scoped to the StarDict/non-logical
//! path: Lingvo-only features (logical <def> numbering, RTL language
//! database, audio-link JavaScript) are intentionally omitted and are
//! replaced with static placeholders where they would otherwise apply.

use scraper::{ElementRef, Html, Node};

const PICTURE_EXTS: &[&str] = &[
    "jpg", "jpeg", "jpe", "png", "gif", "bmp", "tif", "tiff", "tga", "pcx", "ico", "webp", "svg",
];
const SOUND_EXTS: &[&str] = &[
    "wav", "au", "voc", "ogg", "oga", "mp3", "m4a", "aac", "flac", "mid", "kar",
];

fn extension_of(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    lower.rsplit('.').next().unwrap_or("").to_string()
}

fn is_picture(name: &str) -> bool {
    PICTURE_EXTS.contains(&extension_of(name).as_str())
}

fn is_sound(name: &str) -> bool {
    SOUND_EXTS.contains(&extension_of(name).as_str())
}

/// Converts the "everything is a sequence" preprocessing step: trailing
/// spaces after a newline become &nbsp;, newlines become <br/>.
fn preprocess(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 32);
    let mut after_eol = false;
    for c in input.chars() {
        match c {
            '\n' => {
                after_eol = true;
                out.push_str("<br/>");
            }
            '\r' => {}
            ' ' => {
                if after_eol {
                    out.push_str("&nbsp;");
                    continue;
                }
                out.push(' ');
            }
            _ => {
                after_eol = false;
                out.push(c);
            }
        }
    }
    // <nu /> is not valid HTML5 but must not confuse the parser.
    let mut out = out.replace("<nu />", "");
    // XDXF reuses <tr> for transcription; html5/table parsing would
    // relocate those elements. Rename HTML table-related tags to
    // opaque placeholder names before parsing.
    for tag in ["tr", "td", "th", "table", "thead", "tbody", "caption"] {
        let re = regex::Regex::new(&format!(r"<(/?){tag}(\s|>|/)")).expect("valid regex");
        out = re.replace_all(&out, format!("<${{1}}xdft_{tag}${{2}}")).into_owned();
    }
    out
}

fn escape_text(text: &str) -> String {
    crate::htmlescape::escape(text)
}

/// Element text concatenated (like Qt's el.text()).
fn element_text(el: &ElementRef) -> String {
    el.text().collect()
}

fn attr(el: &ElementRef, name: &str) -> Option<String> {
    el.value().attr(name).map(|v| v.to_string())
}

fn emit_children(el: &ElementRef, out: &mut String) {
    for child in el.children() {
        match child.value() {
            Node::Text(text) => out.push_str(&escape_text(text)),
            Node::Element(_) => {
                if let Some(element) = ElementRef::wrap(child) {
                    emit_element(&element, out);
                }
            }
            _ => {}
        }
    }
}

fn emit_element(el: &ElementRef, out: &mut String) {
    let name = el.value().name().to_ascii_lowercase();

    // <ex>: Example → span.xdxf_ex_old (StarDict, non-logical format)
    if name == "ex" {
        push_open(out, "span", &[("class", "xdxf_ex_old")]);
        let author = attr(el, "author");
        let source = attr(el, "source");
        emit_children(el, out);
        if author.is_some() || source.is_some() {
            let mut text = author.unwrap_or_default();
            if let Some(source) = source {
                if !text.is_empty() {
                    text.push_str(", ");
                }
                text.push_str(&source);
            }
            push_open(out, "span", &[("class", "xdxf_ex_source")]);
            out.push_str(&escape_text(&text));
            out.push_str("</span>");
        }
        out.push_str("</span>");
        return;
    }

    if name == "ex_orig" || name == "ex_tran" {
        let class = if name == "ex_orig" { "xdxf_ex_orig" } else { "xdxf_ex_tran" };
        push_open(out, "span", &[("class", class)]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "mrkd" {
        push_open(out, "span", &[("class", "xdxf_ex_markd")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "k" {
        // STARDICT: key → span.xdxf_k
        push_open(out, "span", &[("class", "xdxf_k")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "opt" {
        push_open(out, "span", &[("class", "xdxf_opt")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "kref" {
        // Reference to another headword
        let target = element_text(el);
        let mut href = format!("bword:{target}");
        if let Some(idref) = attr(el, "idref") {
            href.push('#');
            href.push_str(&idref);
        }
        push_open(out, "a", &[("href", &href), ("class", "xdxf_kref")]);
        emit_children(el, out);
        out.push_str("</a>");
        if let Some(kcmt) = attr(el, "kcmt") {
            out.push(' ');
            out.push_str(&escape_text(&kcmt));
        }
        return;
    }

    if name == "iref" {
        let ref_attr = attr(el, "href").filter(|s| !s.is_empty()).unwrap_or_else(|| element_text(el));
        push_open(out, "a", &[("href", &ref_attr)]);
        emit_children(el, out);
        out.push_str("</a>");
        return;
    }

    if name == "abr" || name == "abbr" {
        push_open(out, "span", &[("class", "xdxf_abbr")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "dtrn" {
        push_open(out, "span", &[("class", "xdxf_dtrn")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "c" {
        let style = match attr(el, "c") {
            Some(c) => format!("color:{c}"),
            None => "color:blue".to_string(),
        };
        push_open(out, "span", &[("style", &style)]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "co" {
        push_open(out, "span", &[("class", "xdxf_co_old")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "gr" || name == "pos" || name == "tense" {
        push_open(out, "span", &[("class", "xdxf_gr_old")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "tr" || name == "xdft_tr" {
        push_open(out, "span", &[("class", "xdxf_tr_old")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    if name == "img" {
        let mut attributes = Vec::new();
        for key in ["src", "losrc", "hisrc"] {
            if let Some(src) = attr(el, key) {
                attributes.push((key, format!("bres://{src}")));
            }
        }
        let plain: Vec<(&str, &str)> = attributes.iter().map(|(k, v)| (*k, v.as_str())).collect();
        push_open(out, "img", &plain);
        return;
    }

    if name == "rref" {
        let filename = element_text(el).trim().to_string();
        if is_picture(&filename) {
            let alt = escape_text(&filename);
            push_open(out, "img", &[("src", &format!("bres://{filename}")), ("alt", &alt)]);
            return;
        }
        if is_sound(&filename) {
            let href = format!("gdau://{filename}");
            push_open(out, "a", &[("href", &href), ("class", "xdxf_wav")]);
            out.push_str("\u{25B6} "); // play triangle
            out.push_str(&escape_text(&filename));
            out.push_str("</a>");
            return;
        }
        push_open(out, "span", &[("class", "xdxf_rref")]);
        emit_children(el, out);
        out.push_str("</span>");
        return;
    }

    // Void elements
    if name == "br" || name == "hr" {
        out.push('<');
        out.push_str(&name);
        out.push('>');
        return;
    }

    // Pass-through: block elements (placeholders from preprocess are dropped)
    if matches!(
        name.as_str(),
        "xdft_table" | "xdft_thead" | "xdft_tbody" | "xdft_caption" | "xdft_td" | "xdft_th"
    ) {
        emit_children(el, out);
        return;
    }

    if matches!(
        name.as_str(),
        "div" | "p" | "table" | "tr" | "td" | "th" | "ul" | "ol" | "li" | "dl"
            | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
    ) {
        out.push('<');
        out.push_str(&name);
        out.push('>');
        emit_children(el, out);
        out.push_str("</");
        out.push_str(&name);
        out.push('>');
        return;
    }

    // Everything else: render children without the wrapper
    emit_children(el, out);
}

fn push_open(out: &mut String, tag: &str, attributes: &[(&str, &str)]) {
    out.push('<');
    out.push_str(tag);
    for (key, value) in attributes {
        out.push(' ');
        out.push_str(key);
        out.push_str("=\"");
        out.push_str(&escape_text(value));
        out.push('"');
    }
    out.push('>');
}

/// Converts an XDXF fragment to HTML (StarDict non-logical format).
pub fn convert_stardict(input: &str) -> String {
    let wrapped = format!("<div class=\"sdct_x\">{}</div>", preprocess(input));
    let document = Html::parse_fragment(&wrapped);
    let selector = scraper::Selector::parse("div.sdct_x").expect("valid selector");

    let mut out = String::with_capacity(input.len() * 2);
    match document.select(&selector).next() {
        Some(div) => {
            out.push_str("<div class=\"sdct_x\">");
            emit_children(&div, &mut out);
            out.push_str("</div>");
        }
        None => {
            out.push_str("<div class=\"sdct_x\">");
            out.push_str(&escape_text(input));
            out.push_str("</div>");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k_and_trs() {
        let html = convert_stardict("<k>hello</k><tr>həˈləʊ</tr>");
        assert!(html.contains("class=\"xdxf_k\""));
        assert!(html.contains("hello"));
        assert!(html.contains("class=\"xdxf_tr_old\""));
    }

    #[test]
    fn kref_becomes_bword_link() {
        let html = convert_stardict("<kref>world</kref>");
        assert!(html.contains("href=\"bword:world\""));
        assert!(html.contains("class=\"xdxf_kref\""));
    }

    #[test]
    fn color_and_c_element() {
        let html = convert_stardict(r#"<c c="red">x</c>"#);
        assert!(html.contains("style=\"color:red\""));
    }

    #[test]
    fn rref_picture_and_sound() {
        let html = convert_stardict("<rref>pic.png</rref>");
        assert!(html.contains("<img"), "got {html}");
        let html2 = convert_stardict("<rref>sound.mp3</rref>");
        assert!(html2.contains("gdau://sound.mp3"), "got {html2}");
    }

    #[test]
    fn malformed_xml_falls_back_gracefully() {
        // Unclosed tag: html5ever is lenient, must not panic
        let html = convert_stardict("<k>unclosed");
        assert!(html.contains("xdxf_k"));
    }
}
