//! Wildcard-to-regex translation, ported from `wildcard.cc`.

/// Translates a wildcard pattern (`*`, `?`, `[...]`, `\` escapes)
/// to an equivalent regular expression string.
pub fn wildcards_to_regexp(wc_str: &str) -> String {
    let wc: Vec<char> = wc_str.chars().collect();
    let wlen = wc.len();
    let mut rx = String::with_capacity(wc_str.len() + 16);
    let mut i = 0usize;
    let mut is_escaping = false;

    while i < wlen {
        let c = wc[i];
        i += 1;
        match c {
            '\\' => {
                if is_escaping {
                    rx.push_str("\\\\");
                }
                if i == wlen {
                    rx.push_str("\\\\");
                }
                is_escaping = true;
            }
            '*' => {
                if is_escaping {
                    rx.push_str("\\*");
                    is_escaping = false;
                } else {
                    rx.push_str(".*");
                }
            }
            '?' => {
                if is_escaping {
                    rx.push_str("\\?");
                    is_escaping = false;
                } else {
                    rx.push('.');
                }
            }
            '$' | '(' | ')' | '+' | '.' | '^' | '{' | '|' | '}' => {
                if is_escaping {
                    is_escaping = false;
                    rx.push_str("\\\\");
                }
                rx.push('\\');
                rx.push(c);
            }
            '[' => {
                if is_escaping {
                    is_escaping = false;
                    rx.push_str("\\[");
                } else {
                    let mut tmp = String::from('[');
                    if i < wlen && wc[i] == '!' {
                        tmp.push('^');
                        i += 1;
                    }
                    while i < wlen && wc[i] != ']' {
                        if wc[i] == '\\' {
                            tmp.push('\\');
                        }
                        tmp.push(wc[i]);
                        i += 1;
                    }
                    if i < wlen {
                        rx.push_str(&tmp);
                    } else {
                        rx.push_str(&regex_escape(&tmp));
                    }
                }
            }
            ']' => {
                if is_escaping {
                    is_escaping = false;
                    rx.push('\\');
                }
                rx.push(c);
            }
            _ => {
                if is_escaping {
                    is_escaping = false;
                    rx.push_str("\\\\");
                }
                rx.push(c);
            }
        }
    }

    rx
}

fn regex_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for c in input.chars() {
        if matches!(c, '\\' | '.' | '*' | '+' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '^' | '$' | '|') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        assert_eq!(wildcards_to_regexp("*.cpp"), ".*\\.cpp");
        assert_eq!(wildcards_to_regexp("a?c"), "a.c");
        assert_eq!(wildcards_to_regexp("a[0-9]"), "a[0-9]");
        assert_eq!(wildcards_to_regexp("a[!0-9]"), "a[^0-9]");
        assert_eq!(wildcards_to_regexp("a\\*b"), "a\\*b");
    }
}
