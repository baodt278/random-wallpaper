#!/usr/bin/env python3
"""Checks that the documents agree with each other and with the project. Works for any kind of project.
Usage: python3 tools/check_docs.py [project folder]"""
import pathlib, re, subprocess, sys

ROOT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parent.parent).resolve()
DROPPED = "đã bỏ"
errors = []

def read(name):
    f = ROOT / name
    if f.exists():
        return f.read_text(encoding="utf-8")
    errors.append(f"{name}: missing")
    return ""

def rows(text, letter):
    """The table rows that start with a code: {code: rest}."""
    out = {}
    for code, rest in re.findall(rf"^\| *({letter}\d+) *\|(.*)$", text, flags=re.M):
        if code in out:
            errors.append(f"{code} is there twice, take the next free number")
        out[code] = rest
    return out

req, testing, changes = read("docs/REQUIREMENTS.md"), read("docs/TESTING.md"), read("CHANGELOG.md")
wanted, limits = rows(req, "R"), rows(req, "C")
rows(testing, "T")

# "R01, R03" and "R01–R03" both count
def codes(text):
    found = set(re.findall(r"\b[RC]\d+\b", text))
    for a, b in re.findall(r"\bR(\d+)\s*[–-]\s*R(\d+)\b", text):
        found |= {f"R{n:0{len(a)}}" for n in range(int(a), int(b) + 1)}
    return found

tested = codes(testing)
for code, rest in wanted.items():
    if code not in tested and DROPPED not in rest.lower():
        errors.append(f"docs/TESTING.md: nothing tests {code}. Add a test or a step for it")
for name, text in (("docs/TESTING.md", testing), ("CHANGELOG.md", changes)):
    for code in sorted(codes(text) - set(wanted) - set(limits)):
        errors.append(f"{name}: {code} is not in docs/REQUIREMENTS.md")

listed = subprocess.run(["git", "-C", ROOT, "ls-files", "-co", "--exclude-standard", "-z"], capture_output=True)
if listed.returncode:
    sys.exit(f"{ROOT} is not a git repository, run git init first")
files = [ROOT / n for n in listed.stdout.decode().split("\0") if n and (ROOT / n).is_file()]
tests = {f.stem for f in files if re.fullmatch(r"\w+Test\.(java|kt)|\w+(\.test|\.spec)\.(js|ts|tsx)|test_\w+\.py|\w+_test\.(py|go|dart)", f.name)}
named = set(re.findall(r"`([\w.]+)`", testing))
for t in sorted(tests - named - {n.rsplit(".", 1)[0] for n in named}):
    errors.append(f"docs/TESTING.md: {t} is not listed")
for n in sorted(n for n in named if re.fullmatch(r"\w+Test", n) and n not in tests):
    errors.append(f"docs/TESTING.md: {n} does not exist")

# The newest version in the changelog is the one being built
version = None
for name, pattern in (("AndroidManifest.xml", r'versionName="([^"]+)"'), ("package.json", r'"version"\s*:\s*"([^"]+)"'), ("pom.xml", r"(?s)</parent>.*?<version>([^<]+)<"), ("pubspec.yaml", r"^version:\s*([\d.]+)"), ("pyproject.toml", r'^version\s*=\s*"([^"]+)"')):
    if version is None and (ROOT / name).exists() and (m := re.search(pattern, (ROOT / name).read_text(encoding="utf-8"), flags=re.M)):
        version = (name, m[1])
newest = re.search(r"^## v?(\d[\w.]*)", changes, flags=re.M)
if changes and not newest:
    errors.append("CHANGELOG.md: no version, write one as ## 0.1")
elif version and newest and version[1] != newest[1]:
    errors.append(f"CHANGELOG.md: the newest version is {newest[1]} but {version[0]} says {version[1]}")

for f in files:
    if f.suffix != ".md":
        continue
    text, where = f.read_text(encoding="utf-8"), f.relative_to(ROOT)
    text = re.sub(r"```.*?```|`[^`\n]*`", "", text, flags=re.S)
    if m := re.search(r"\{\{.*?\}\}", text):
        errors.append(f"{where}: fill in {m[0]}")
    for link in re.findall(r"\]\(([^)#\s]+)(?:#[^)]*)?\)", text):
        to = (f.parent / link).resolve()
        if not re.match(r"[a-z]+:", link) and to.is_relative_to(ROOT) and not to.exists():        # ../../releases is a page on GitHub
            errors.append(f"{where}: {link} does not exist")

print("\n".join(errors) if errors else f"documents ok ({len(wanted)} requirements, all tested)")
sys.exit(bool(errors))
