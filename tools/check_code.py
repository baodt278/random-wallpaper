#!/usr/bin/env python3
"""Checks the rules of docs/CODE_STYLE.md that a machine can check: English names and comments, and every text in both languages.
Usage: python3 tools/check_code.py [project folder]"""
import json, pathlib, re, subprocess, sys

ROOT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parent.parent).resolve()
JS = {".ts", ".tsx", ".js", ".jsx", ".mjs"}
CODE = {".ts", ".tsx", ".js", ".jsx", ".mjs", ".rs", ".java", ".kt", ".dart", ".css", ".sql"}
ACCENT = re.compile(r"[À-ÖØ-öø-ỹ]")
# Vietnamese words that people type without accents in names. Words that are also English are left out.
WORDS = {"nguoi", "danh", "sach", "xoa", "sua", "luu", "ngay", "thang", "khoa", "tep", "sdt", "khach", "mat", "khau", "taikhoan", "matkhau", "nguoidung", "donhang", "sanpham", "hoten", "diachi", "timkiem"} - {"mat"}
# A call that takes the English and the Vietnamese text side by side.
BOTH = {"tr", "live", "trf"}
# The name of a language is written in that language.
OWN_NAME = {"Tiếng Việt"}
# The kinds of language file: English, Vietnamese.
PAIRS = [("en.json", "vi.json"), ("app_en.arb", "app_vi.arb"), ("messages.properties", "messages_vi.properties")]
# Files, or folders ending in /, where Vietnamese is right, each with its reason: {"src/chapters.rs": "words that begin a
# chapter in Vietnamese books"}. Names stay English there too.
allowed_file = ROOT / "tools/allowed.json"
ALLOWED = json.loads(allowed_file.read_text(encoding="utf-8"))["vietnamese"] if allowed_file.exists() else {}
errors = []

listed = subprocess.run(["git", "-C", ROOT, "ls-files", "-co", "--exclude-standard", "-z"], capture_output=True)
if listed.returncode:
    sys.exit(f"{ROOT} is not a git repository, run git init first")
files = [ROOT / n for n in listed.stdout.decode().split("\0") if n and (ROOT / n).is_file()]

QUOTED = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])*\'', re.S)
REGEX = re.compile(r"/(?![/*])(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\[\n])+/\w*")
RAW = re.compile(r'b?r(#*)".*?"\1', re.S)
CHAR = re.compile(r"b?'(?:\\(?:u\{[^}]*\}|x\w\w|.)|[^'\\])'")
NAME = re.compile(r"[^\W\d]\w*")

def template(text, i):
    """The end of the `text ${code}` that starts at i, and its two kinds of parts: (is code, start, end)."""
    found, start, i = [], i, i + 1
    while i < len(text) and text[i] != "`":
        if text[i] == "\\":
            i += 2
        elif text.startswith("${", i):
            found.append((False, start, i))
            depth, inner = 1, i + 2
            i = inner
            while i < len(text) and depth:
                c = text[i]
                if c == "`":
                    i = template(text, i)[0]
                    continue
                if c in "\"'" and (m := QUOTED.match(text, i)):
                    i = m.end()
                    continue
                if c == "/" and text[inner:i].rstrip()[-1:] in ("", *"(,=:[!&|?{;>") and (m := REGEX.match(text, i)):
                    i = m.end()
                    continue
                depth += (c == "{") - (c == "}")
                i += 1
            found.append((True, inner, i - 1))
            start = i
        else:
            i += 1
    return i + 1, found + [(False, start, min(i + 1, len(text)))]

def scan(text, kind, i=0, end=None):
    """The comments, strings, names and brackets of a file: (what, where, text)."""
    end, before = len(text) if end is None else end, ""
    while i < end:
        c, m = text[i], None
        what = None
        if kind == ".sql" and text.startswith("--", i) or kind not in (".sql", ".css") and text.startswith("//", i):
            j = text.find("\n", i)
            what, j = "comment", end if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i)
            what, j = "comment", end if j < 0 else j + 2
        elif c == "`" and kind in JS:
            j, found = template(text, i)
            for is_code, a, b in found:
                if is_code:
                    yield from scan(text, kind, a, b)
                else:
                    yield "string", a, text[a:b]
            i, before = j, "x"
            continue
        elif text.startswith('"""', i) and kind in (".java", ".kt", ".dart"):
            j = text.find('"""', i + 3)
            what, j = "string", end if j < 0 else j + 3
        elif kind == ".rs" and c in "br" and not (i and (text[i - 1].isalnum() or text[i - 1] == "_")) and (m := RAW.match(text, i)):
            what, j = "string", m.end()
        elif kind == ".rs" and c in "b'" and (m := CHAR.match(text, i)):
            what, j = "string", m.end()
        elif (c == '"' or c == "'" and kind != ".rs") and (m := QUOTED.match(text, i)):
            what, j = "string", m.end()
        elif c == "/" and kind in JS and before not in ("x", ")") and (m := REGEX.match(text, i)):
            what, j = "pattern", m.end()
        elif m := NAME.match(text, i):
            what, j = "name", m.end()
        elif c in "()":
            what, j = ("open" if c == "(" else "close"), i + 1
        else:
            if not c.isspace():
                before = ")" if c in ")]}" else c
            i += 1
            continue
        yield what, i, text[i:j]
        # After a word or a value a slash divides; after `return` and the like it starts a pattern
        if what != "comment":
            before = {"close": ")", "open": "("}.get(what, "" if text[i:j] in ("return", "case", "typeof", "in", "of") else "x")
        i = j

def parts(name):
    return {w.lower() for w in re.findall(r"[A-Z]?[a-z]+|[A-Z]+(?![a-z])", name)}

for f in files:
    where = f.relative_to(ROOT)
    if f.suffix not in CODE or f.name.endswith(".d.ts"):
        continue
    if ACCENT.search(str(where)) or parts(f.stem) & WORDS:
        errors.append(f"{where}: name the file in English")
    text = f.read_text(encoding="utf-8")
    # A test may name the text it expects to see
    free = bool({"test", "tests"} & set(where.parts)) or ".test." in f.name or f.stem == "tests"
    is_allowed = any(where.as_posix() == a or a.endswith("/") and where.as_posix().startswith(a) for a in ALLOWED)
    tests_from = text.find("#[cfg(test)]\nmod ") if f.suffix == ".rs" else -1
    if tests_from >= 0 and "{" not in text[tests_from:].split("\n")[1]:
        tests_from = -1        # only says that the tests are in another file
    calls, last, seen = [], "", set()
    for kind, at, s in scan(text, f.suffix):
        line = text.count("\n", 0, at) + 1
        is_test = free or is_allowed or 0 <= tests_from < at
        problem = None
        if kind == "open":
            calls.append(last)
        elif kind == "close":
            calls and calls.pop()
        elif kind == "comment" and ACCENT.search(s) and not is_allowed:
            problem = "write the comment in English"
        elif kind == "string" and ACCENT.search(s) and not is_test and not BOTH & set(calls) and s[1:-1] not in OWN_NAME:
            problem = f"put this text in the language files: {s[:40]}"
        elif kind == "name" and f.suffix in (".tsx", ".jsx") and (is_allowed or ACCENT.search(s)):
            problem = None if is_test else "put the text between the tags in the language files"
        elif kind == "name" and (ACCENT.search(s) or parts(s) & WORDS):
            problem = f"use an English name instead of {s}"
        if problem and (line, problem) not in seen:
            seen.add((line, problem))
            errors.append(f"{where}:{line}: {problem}")
        if kind != "comment":
            last = s if kind == "name" else ""

def flat(value, start=""):
    if not isinstance(value, dict):
        return {start: value}
    return {k: v for key, item in value.items() for k, v in flat(item, f"{start}.{key}" if start else key).items()}

def read(f):
    text = f.read_text(encoding="utf-8")
    if f.suffix == ".properties":
        return {k.strip(): v.strip() for k, eq, v in (line.partition("=") for line in text.splitlines()) if eq and not k.startswith("#")}
    return {k: v for k, v in flat(json.loads(text)).items() if not k.startswith("@")}

def holes(s):
    # In a sentence with plural or select, the braces also hold words. There only the names being asked about count.
    return set(re.findall(r"\{(\w+)\s*,\s*(?:plural|select)", s) or re.findall(r"\{(\w+)\}", s))

languages = 0
for f in files:
    for en, vi in PAIRS:
        if f.name == vi and not f.with_name(en).exists():
            errors.append(f"{f.relative_to(ROOT)}: {en} is missing next to it")
        if f.name != en:
            continue
        other, where = f.with_name(vi), f.with_name(vi).relative_to(ROOT)
        if not other.exists():
            errors.append(f"{where}: missing, every text needs both languages")
            continue
        languages += 1
        a, b = read(f), read(other)
        errors += [f"{where}: {k} is missing" for k in sorted(a.keys() - b.keys())]
        errors += [f"{where}: {k} is not in {en}" for k in sorted(b.keys() - a.keys())]
        for k in sorted(a.keys() & b.keys()):
            if not str(a[k]).strip() or not str(b[k]).strip():
                errors.append(f"{where}: {k} is empty")
            elif holes(str(a[k])) != holes(str(b[k])):
                errors.append(f"{where}: {k} must have the same {{…}} as in {en}")

print("\n".join(errors) if errors else f"code style ok ({languages} pairs of language files)")
sys.exit(bool(errors))
