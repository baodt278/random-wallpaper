#!/usr/bin/env python3
"""Writes one version number in every place that needs it. Usage: python3 tools/set_version.py 0.2.0"""
import pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
if len(sys.argv) != 2 or not re.fullmatch(r"\d+\.\d+\.\d+", sys.argv[1]):
    sys.exit(__doc__)
# file, pattern, how many times: package-lock.json names the app twice at its top
PLACES = [
    ("package.json", r'("version": ")[^"]+', 1),
    ("package-lock.json", r'("version": ")[^"]+', 2),
    ("src-tauri/tauri.conf.json", r'("version": ")[^"]+', 1),
    ("src-tauri/Cargo.toml", r'(?m)(^version = ")[^"]+', 1),
    ("src-tauri/Cargo.lock", r'(name = "random-wallpaper"\nversion = ")[^"]+', 1),
]
for name, pattern, count in PLACES:
    f = ROOT / name
    text, found = re.subn(pattern, rf"\g<1>{sys.argv[1]}", f.read_text(encoding="utf-8"), count=count)
    if found != count:
        sys.exit(f"{name}: the version is not where it should be")
    f.write_text(text, encoding="utf-8")
print(f"version {sys.argv[1]}. Now write it at the top of CHANGELOG.md")
