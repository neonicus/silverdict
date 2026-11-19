//! Unicode folding (case, diacritics, whitespace and punctuation),
//! ported from `folding.cc` / `inc_case_folding.hh` /
//! `inc_diacritic_folding.hh`. The generated tables live in
//! `folding_tables.rs` and must be regenerated with
//! `tools/generate_folding_tables.py`.

use crate::folding_tables::{
    fold_case, fold_case_simple, fold_diacritic, is_punct, is_whitespace, FOLD_CASE_MAX_OUT,
};

pub const VERSION: u32 = 6;

fn is_combining_mark(ch: u32) -> bool {
    matches!(ch,
        0x300..=0x36f |
        0x1dc0..=0x1dff |
        0x20d0..=0x20ff |
        0xfe20..=0xfe2f)
}

fn to_cps(s: &str) -> Vec<u32> {
    s.chars().map(|c| c as u32).collect()
}

fn from_cps(cps: &[u32]) -> String {
    cps.iter().map(|&cp| char::from_u32(cp).unwrap_or('\u{fffd}')).collect()
}

pub use crate::folding_tables::{is_punct as punct, is_whitespace as whitespace};

/// Applies the full folding algorithm (diacritics, whitespace, punctuation
/// removal plus full case folding).
pub fn apply(input: &str, preserve_wildcards: bool) -> String {
    let cps = to_cps(input);

    // First, strip diacritics and apply ws/punctuation removal
    let mut without_diacritics = Vec::with_capacity(cps.len());
    let mut i = 0;
    while i < cps.len() {
        let (ch, consumed) = fold_diacritic(&cps[i..]);
        let keep = !is_combining_mark(ch)
            && !is_whitespace(ch)
            && (!is_punct(ch)
                || (preserve_wildcards && matches!(ch, 0x5c | 0x3f | 0x2a | 0x5b | 0x5d)));
        if keep {
            without_diacritics.push(ch);
        }
        i += consumed.max(1);
    }

    // Now, fold the case
    let mut out = Vec::with_capacity(without_diacritics.len() * FOLD_CASE_MAX_OUT);
    let mut buf = [0u32; FOLD_CASE_MAX_OUT];
    for cp in without_diacritics {
        let n = fold_case(cp, &mut buf);
        out.extend_from_slice(&buf[..n]);
    }
    from_cps(&out)
}

/// Only simple case folding.
pub fn apply_simple_case_only(input: &str) -> String {
    input.chars().map(|c| char::from_u32(fold_case_simple(c as u32)).unwrap_or(c)).collect()
}

/// Only full case folding (ligatures decomposed).
pub fn apply_full_case_only(input: &str) -> String {
    let mut out = Vec::with_capacity(input.len() * FOLD_CASE_MAX_OUT);
    let mut buf = [0u32; FOLD_CASE_MAX_OUT];
    for c in input.chars() {
        let n = fold_case(c as u32, &mut buf);
        out.extend_from_slice(&buf[..n]);
    }
    from_cps(&out)
}

/// Only diacritics folding (combining marks stripped).
pub fn apply_diacritics_only(input: &str) -> String {
    let cps = to_cps(input);
    let mut out = Vec::with_capacity(cps.len());
    let mut i = 0;
    while i < cps.len() {
        let (ch, consumed) = fold_diacritic(&cps[i..]);
        if !is_combining_mark(ch) {
            out.push(ch);
        }
        i += consumed.max(1);
    }
    from_cps(&out)
}

/// Only punctuation removal.
pub fn apply_punct_only(input: &str) -> String {
    input.chars().filter(|&c| !is_punct(c as u32)).collect()
}

/// Only whitespace removal.
pub fn apply_whitespace_only(input: &str) -> String {
    input.chars().filter(|&c| !is_whitespace(c as u32)).collect()
}

/// Whitespace and punctuation removal.
pub fn apply_whitespace_and_punct_only(input: &str) -> String {
    input.chars().filter(|&c| !is_whitespace(c as u32) && !is_punct(c as u32)).collect()
}

/// Removes whitespace or punctuation from both ends.
pub fn trim_whitespace_or_punct(input: &str) -> &str {
    input.trim_matches(|c| {
        let cp = c as u32;
        is_whitespace(cp) || is_punct(cp)
    })
}

/// Removes whitespace from both ends.
pub fn trim_whitespace(input: &str) -> &str {
    input.trim_matches(|c| is_whitespace(c as u32))
}

/// Turns any sequences of consecutive whitespace into a single basic space.
pub fn normalize_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pending_ws = false;
    for c in input.chars() {
        if is_whitespace(c as u32) {
            pending_ws = true;
            continue;
        }
        if pending_ws && !out.is_empty() {
            out.push(' ');
        }
        pending_ws = false;
        out.push(c);
    }
    out
}

/// Escapes the wildcard symbols `\`, `?`, `*`, `[`, `]` with a backslash.
pub fn escape_wildcard_symbols(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for c in input.chars() {
        if matches!(c, '\\' | '?' | '*' | '[' | ']') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Reverses `escape_wildcard_symbols`.
pub fn unescape_wildcard_symbols(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut escaping = false;
    for c in input.chars() {
        if escaping {
            match c {
                '\\' | '?' | '*' | '[' | ']' => out.push(c),
                _ => {
                    out.push('\\');
                    out.push(c);
                }
            }
            escaping = false;
        } else if c == '\\' {
            escaping = true;
        } else {
            out.push(c);
        }
    }
    if escaping {
        out.push('\\');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_case() {
        assert_eq!(apply_simple_case_only("AbC"), "abc");
    }

    #[test]
    fn full_case() {
        // U+00DF (ß) folds to "ss"
        assert_eq!(apply_full_case_only("ß"), "ss");
        // U+00B5 (micro) folds to U+03BC (mu)
        assert_eq!(apply_full_case_only("\u{b5}"), "\u{3bc}");
    }

    #[test]
    fn diacritics() {
        assert_eq!(apply_diacritics_only("áéíóú ñ"), "aeiou n");
        assert_eq!(apply_diacritics_only("a\u{301}"), "a"); // a + combining acute
    }

    #[test]
    fn full_apply() {
        assert_eq!(apply("  ÁÉÍ! ", false), "aei");
        assert_eq!(apply("ΑΒΓ", false), "αβγ");
    }

    #[test]
    fn wildcards() {
        assert_eq!(escape_wildcard_symbols("a*b?"), "a\\*b\\?");
        assert_eq!(unescape_wildcard_symbols("a\\*b\\?"), "a*b?");
    }

    #[test]
    fn normalization() {
        assert_eq!(normalize_whitespace("a  b\n\t c"), "a b c");
        assert_eq!(trim_whitespace_or_punct(" -hello, "), "hello");
    }
}
