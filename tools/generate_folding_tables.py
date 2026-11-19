#!/usr/bin/env python3
# Converts GoldenDict's generated C++ Unicode tables into Rust source.
# Reads:  inc_case_folding.hh  inc_diacritic_folding.hh  folding.cc
# Writes: crates/goldendict-core/src/folding_tables.rs
import re, sys, pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/goldendict-core/src/folding_tables.rs"

def read(name):
    return (ROOT / name).read_text(encoding="utf-8").splitlines()

def hexval(tok):
    return int(tok, 16)

# ---------- foldCase (full case folding, up to 3 outputs) ----------
def parse_fold_case(lines):
    # find body
    start = next(i for i, l in enumerate(lines) if l.startswith("size_t foldCase"))
    body = []
    depth = 0
    for l in lines[start:]:
        depth += l.count("{") - l.count("}")
        if depth == 0 and body:
            break
        body.append(l)
    arms = []
    default = None
    for l in body:
        m = re.match(r"\s*case (0x[0-9a-fA-F]+):\s*(.*)return (\d+);", l)
        if m:
            in_cp = hexval(m.group(1))
            rest, n = m.group(2), int(m.group(3))
            outs = [int(x, 16) for x in re.findall(r"out\s*(?:\[\s*\d+\s*\])?\s*=\s*(0x[0-9a-fA-F]+)", rest)]
            # first form is "*out = 0x.." ; findall grabs those too
            assert len(outs) == n, (l, outs, n)
            arms.append((in_cp, outs))
            continue
        m = re.match(r"\s*default:\s*\*out = in;\s*return 1;", l)
        if m:
            default = True
    assert default
    return arms

# ---------- foldCaseSimple ----------
def parse_fold_case_simple(lines):
    start = next(i for i, l in enumerate(lines) if l.startswith("wchar foldCaseSimple"))
    arms = []
    for l in lines[start:]:
        if l.startswith("}"):
            break
        m = re.match(r"\s*case (0x[0-9a-fA-F]+):\s*return (0x[0-9a-fA-F]+);", l)
        if m:
            arms.append((hexval(m.group(1)), hexval(m.group(2))))
    return arms

# ---------- foldDiacritic: recursive descent ----------
TOKEN = re.compile(
    r"(?P<switch>switch\s*\(\s*in\[\s*(\d+)\s*\]\s*\))|"
    r"(?P<ifgt>if\s*\(\s*size\s*>\s*(\d+)\s*\))|"
    r"(?P<ifsz>if\s*\(\s*size\s*\))|"
    r"(?P<case>case\s+(0x[0-9a-fA-F]+)\s*:)|"
    r"(?P<ret>consumed\s*=\s*(\d+)\s*;\s*return\s+(0x[0-9a-fA-F]+|\*in)\s*;)|"
    r"(?P<lbrace>\{)|(?P<rbrace>\})"
)

def tokenize(lines, start_pred):
    start = next(i for i, l in enumerate(lines) if start_pred(l))
    src = "\n".join(lines[start:])
    tokens = []
    for m in TOKEN.finditer(src):
        if m.group("switch"):
            tokens.append(("switch", int(m.group(2))))
        elif m.group("ifgt"):
            tokens.append(("ifgt", int(m.group(4))))
        elif m.group("ifsz"):
            tokens.append(("ifsz",))
        elif m.group("case"):
            tokens.append(("case", hexval(m.group(7))))
        elif m.group("ret"):
            tgt = m.group(10)
            tokens.append(("ret", int(m.group(9)), tgt))
        elif m.group("lbrace"):
            tokens.append(("{",))
        elif m.group("rbrace"):
            tokens.append(("}",))
    return tokens

class Parser:
    def __init__(self, tokens):
        self.toks = tokens
        self.i = 0

    def peek(self):
        return self.toks[self.i] if self.i < len(self.toks) else None

    def next(self):
        t = self.toks[self.i]; self.i += 1; return t

    def expect(self, kind):
        t = self.next()
        assert t[0] == kind, (kind, t)
        return t

    def parse_block(self):
        """Parse a brace-delimited list of statements until closing brace."""
        self.expect("{")
        stmts = []
        while True:
            t = self.peek()
            if t is None:
                break
            if t[0] == "}":
                self.next()
                break
            stmts.append(self.parse_stmt())
        return stmts

    def parse_stmt(self):
        t = self.peek()
        if t[0] == "switch":
            self.next()
            return ("switch", t[1], self.parse_block())
        if t[0] == "ifgt":
            self.next()
            return ("ifgt", t[1], self.parse_block())
        if t[0] == "ifsz":
            self.next()
            return ("ifsz", self.parse_block())
        if t[0] == "ret":
            self.next()
            return ("ret", t[1], t[2])
        if t[0] == "case":
            return self.parse_case()
        raise AssertionError(f"unexpected {t}")

    def parse_case(self):
        t = self.expect("case")
        stmts = []
        while True:
            t2 = self.peek()
            assert t2 is not None, "unterminated case"
            if t2[0] in ("case", "}"):
                break
            stmts.append(self.parse_stmt())
        return ("case", t[1], stmts)

def emit_stmts(stmts, ind):
    out = []
    pad = "    " * ind
    for s in stmts:
        if s[0] == "case":
            out.append(f"{pad}0x{s[1]:x} => {{")
            out += emit_stmts(s[2], ind + 1)
            out.append(f"{pad}}}")
        elif s[0] == "switch":
            idx = s[1]
            arms = s[2]
            out.append(f"{pad}match input.get({idx}) {{")
            for a in arms:
                out.append(f"{pad}    Some(&0x{a[1]:x}) => {{")
                out += emit_stmts(a[2], ind + 2)
                out.append(f"{pad}    }}")
            out.append(f"{pad}    _ => {{}}")
            out.append(f"{pad}}}")
        elif s[0] == "ifgt":
            out.append(f"{pad}if input.len() > {s[1]} {{")
            out += emit_stmts(s[2], ind + 1)
            out.append(f"{pad}}}")
        elif s[0] == "ifsz":
            out.append(f"{pad}if !input.is_empty() {{")
            out += emit_stmts(s[1], ind + 1)
            out.append(f"{pad}}}")
        elif s[0] == "ret":
            tgt = s[2]
            if tgt == "*in":
                out.append(f"{pad}return (input[0], 1);")
            else:
                out.append(f"{pad}return ({int(tgt, 16)}, {s[1]});")
        else:
            raise AssertionError(s)
    return out

def parse_fold_diacritic(lines):
    toks = tokenize(lines, lambda l: l.startswith("wchar foldDiacritic"))
    p = Parser(toks)
    # Skip the function body's opening brace.
    if p.peek() == ("{",):
        p.next()
    stmts = []
    while p.peek() is not None:
        if p.peek()[0] == "}":  # function's closing brace
            break
        stmts.append(p.parse_stmt())
    return stmts

# ---------- isPunct / isWhitespace from folding.cc ----------
def extract_cp_list(lines, func_name):
    start = next(i for i, l in enumerate(lines) if l.startswith(f"bool {func_name}"))
    cps = []
    for l in lines[start:]:
        if l.startswith("}"):
            break
        for m in re.finditer(r"case\s+(?:'(\\?.)'|(0x[0-9a-fA-F]+))\s*:", l):
            if m.group(1):
                esc = m.group(1)
                if esc == "\\n": cps.append(0x0A)
                elif esc == "\\r": cps.append(0x0D)
                elif esc == "\\t": cps.append(0x09)
                else: cps.append(ord(esc))
            else:
                cps.append(hexval(m.group(2)))
    return cps

def main():
    case_lines = read("inc_case_folding.hh")
    diac_lines = read("inc_diacritic_folding.hh")
    folding_lines = read("folding.cc")

    full = parse_fold_case(case_lines)
    simple = parse_fold_case_simple(case_lines)
    diac = parse_fold_diacritic(diac_lines)
    punct = extract_cp_list(folding_lines, "isPunct")
    ws = extract_cp_list(folding_lines, "isWhitespace")

    out = []
    A = out.append
    A("// AUTO-GENERATED from inc_case_folding.hh / inc_diacritic_folding.hh / folding.cc")
    A("// by tools/generate_folding_tables.py. Do not edit by hand.")
    A("")
    A("pub const FOLD_CASE_MAX_OUT: usize = 3;")
    A("")
    A("/// Full case folding (ligatures decomposed). Returns number of u32s written.")
    A("pub fn fold_case(input: u32, out: &mut [u32; FOLD_CASE_MAX_OUT]) -> usize {")
    A("    match input {")
    for in_cp, outs in full:
        writes = " ".join(f"out[{i}] = 0x{o:x};" for i, o in enumerate(outs))
        A(f"        0x{in_cp:x} => {{ {writes} {len(outs)} }}")
    A("        _ => { out[0] = input; 1 }")
    A("    }")
    A("}")
    A("")
    A("/// Simple case folding (single codepoint, or itself).")
    A("pub fn fold_case_simple(input: u32) -> u32 {")
    A("    match input {")
    for in_cp, out_cp in simple:
        A(f"        0x{in_cp:x} => 0x{out_cp:x},")
    A("        _ => input,")
    A("    }")
    A("}")
    A("")
    A("/// Diacritic folding over a codepoint slice. Returns (folded cp, consumed).")
    A("/// Mirrors foldDiacritic() in the original C++.")
    A("pub fn fold_diacritic(input: &[u32]) -> (u32, usize) {")
    body = emit_stmts(diac, 1)
    out += body
    A("    (0, 0)")
    A("}")
    A("")
    A("pub fn is_whitespace(ch: u32) -> bool { matches!(ch,")
    A("    " + " | ".join(f"0x{c:x}" for c in ws) + ")")
    A("}")
    A("pub fn is_punct(ch: u32) -> bool { matches!(ch,")
    A("    " + " | ".join(f"0x{c:x}" for c in punct) + ")")
    A("}")
    A("")

    OUT.write_text("\n".join(out), encoding="utf-8")
    print(f"wrote {OUT}: {len(full)} full-case, {len(simple)} simple-case, "
          f"{len(punct)} punct, {len(ws)} whitespace, diacritic stmts={len(diac)}")

if __name__ == "__main__":
    main()
