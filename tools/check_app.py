#!/usr/bin/env python3
"""Checks what tends to go wrong in a Tauri app: version numbers, the content security policy, HTML made from text,
commands that exist on one side only, and addresses the documents do not mention.
Usage: python3 tools/check_app.py [project folder]"""
import json, pathlib, re, sys

ROOT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parent.parent).resolve()
RUST = ROOT / "src-tauri"
# The only file that may write HTML; it does so with icons drawn in the code.
HTML_FILE = "dom.ts"
# Not places the app talks to: this computer, the name of the SVG format, and names kept free for examples.
LOCAL = re.compile(r"(^|\.)localhost$|^127\.0\.0\.1$|^www\.w3\.org$|(^|\.)example(\.(com|org|net))?$")
errors = []
read = lambda f: f.read_text(encoding="utf-8")

package, conf = json.loads(read(ROOT / "package.json")), json.loads(read(RUST / "tauri.conf.json"))
cargo = re.search(r'^version\s*=\s*"([^"]+)"', read(RUST / "Cargo.toml"), flags=re.M)
versions = {"package.json": package.get("version"), "tauri.conf.json": conf.get("version"), "Cargo.toml": cargo and cargo[1]}
if len(set(versions.values())) != 1:
    errors.append("versions differ, run tools/set_version.py: " + ", ".join(f"{k} {v}" for k, v in versions.items()))

csp = conf.get("app", {}).get("security", {}).get("csp")
if isinstance(csp, dict):
    csp = "; ".join(f"{k} {' '.join(v) if isinstance(v, list) else v}" for k, v in csp.items())
if not csp:
    errors.append("tauri.conf.json: csp is empty, so anything that gets into the page can run and load what it likes")
else:
    rules = {p.split()[0]: p.split()[1:] for p in csp.split(";") if p.strip()}
    if "default-src" not in rules:
        errors.append("tauri.conf.json: csp needs a default-src")
    for name in ("default-src", "script-src"):
        for bad in {"*", "'unsafe-inline'", "'unsafe-eval'", "http:", "https:"} & set(rules.get(name, [])):
            errors.append(f"tauri.conf.json: csp {name} must not contain {bad}")

pages = {f: read(f) for f in sorted((ROOT / "src").rglob("*")) if f.suffix in {".ts", ".tsx", ".js"}}
# What only tests use does not count
rust = {f: re.split(r"#\[cfg\(test\)\]\s*mod \w+ \{", read(f))[0] for f in sorted((RUST / "src").rglob("*.rs")) if f.stem != "tests"}

for f, text in pages.items():
    for m in re.finditer(r"\.(innerHTML|outerHTML)\s*\+?=(?!=)(?!\s*(?:\"\"|''))|\.insertAdjacentHTML\(|document\.write\(", text):
        if f.name != HTML_FILE:
            errors.append(f"{f.relative_to(ROOT)}:{text.count(chr(10), 0, m.start()) + 1}: build elements with h() or textContent, not HTML from text")

all_rust, all_pages = "\n".join(rust.values()), "\n".join(pages.values())
made = set(re.findall(r"#\[tauri::command[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)", all_rust))
listed = {n.split("::")[-1].strip() for block in re.findall(r"generate_handler!\s*\[(.*?)\]", all_rust, flags=re.S) for n in re.sub(r"//[^\n]*", "", block).split(",") if n.strip()}
called = set(re.findall(r"\binvoke\b(?:<[^(]*>)?\(\s*\"(\w+)\"", all_pages))
errors += [f"{n}: is a command but not in generate_handler" for n in sorted(made - listed)]
errors += [f"{n}: the page calls it but Rust does not offer it" for n in sorted(called - listed)]
errors += [f"{n}: no page calls this command, remove it" for n in sorted(listed - called)]

wanted = ROOT / "docs/REQUIREMENTS.md"
known = read(wanted) if wanted.exists() else ""
for f, text in {**pages, **rust}.items():
    text = re.sub(r"^\s*(//|\*|/\*).*$|xmlns(:\w+)?=\\?[\"'][^\"']*", "", text, flags=re.M)
    for host in sorted(set(re.findall(r"https?://([A-Za-z0-9.-]+\.[A-Za-z]{2,}|localhost)", text))):
        if not LOCAL.search(host) and host not in known:
            errors.append(f"{f.relative_to(ROOT)}: talks to {host}, which docs/REQUIREMENTS.md does not mention (C03)")

print("\n".join(errors) if errors else f"app ok (version {versions['package.json']}, {len(listed)} commands)")
sys.exit(bool(errors))
