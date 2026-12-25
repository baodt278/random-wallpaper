#!/usr/bin/env python3
"""Checks that nothing is in the repository that should not be: keys, passwords, archives, backups, very large files.
Usage: python3 tools/check_files.py [project folder]. It never prints a secret, only where it is."""
import json, pathlib, re, subprocess, sys

ROOT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parent.parent).resolve()
# Files that are right to keep although a rule below says no, each with its reason: {"docs/film.mp4": "shown in the README"}
allowed_file = ROOT / "tools/allowed.json"
ALLOWED = json.loads(allowed_file.read_text(encoding="utf-8"))["files"] if allowed_file.exists() else {}
MAX = 1024 * 1024
NAMES = [
    (r"(^|/)\.env(\.(?!example$)[^/]+)?$|\.(keystore|jks|p12|pfx)$|(^|/)id_(rsa|ed25519|ecdsa)$", "a key or a password file, never publish it"),
    (r"\.(zip|rar|7z|tar|tgz|gz|bz2|xz|zst|apk|aab|deb|exe|dmg|msi)$", "an archive or a built package, keep it in the releases"),
    (r"\.(bak|old|orig|rej|swp)$|~$|(^|/)(legacy|backup)/", "an old copy, git keeps the history already"),
]
SECRETS = [
    (r"-----BEGIN (?:[A-Z]+ )*PRIVATE KEY", "a private key"),
    (r"\b(?:gh[pousr]_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{50,})", "a GitHub token"),
    (r"\bglpat-[A-Za-z0-9_-]{20}", "a GitLab token"),
    (r"\bAKIA[0-9A-Z]{16}\b", "an AWS key"),
    (r"\bAIza[A-Za-z0-9_-]{35}", "a Google key"),
    (r"\bsk-(?:ant-|proj-)?[A-Za-z0-9_-]{32,}", "an AI service key"),
    (r"\bxox[abprs]-[A-Za-z0-9-]{10,}", "a Slack token"),
    (r"\w+://[^\s:/@{}$<>\"']+:[^\s:/@{}$<>\"']{6,}@", "a password inside an address"),
]
errors = []
listed = subprocess.run(["git", "-C", ROOT, "ls-files", "-co", "--exclude-standard", "-z"], capture_output=True)
if listed.returncode:
    sys.exit(f"{ROOT} is not a git repository, run git init first")
names = [n for n in listed.stdout.decode().split("\0") if n and (ROOT / n).is_file()]
for name in names:
    if name in ALLOWED:
        continue
    f = ROOT / name
    for pattern, why in NAMES:
        # The Maven and Gradle wrappers are the only jars and zips a build needs, and neither is matched here.
        if re.search(pattern, name, flags=re.I):
            errors.append(f"{name}: {why}")
    if f.stat().st_size > MAX and not name.endswith(("package-lock.json", "Cargo.lock")):
        errors.append(f"{name}: larger than 1 MB, make it smaller or name it with a reason in tools/allowed.json")
        continue
    data = f.read_bytes()
    if b"\0" in data[:8000]:
        continue
    text = data.decode("utf-8", "replace")
    for pattern, what in SECRETS:
        for m in re.finditer(pattern, text):
            errors.append(f"{name}:{text.count(chr(10), 0, m.start()) + 1}: looks like {what}. If it was ever pushed, replace it first, then remove it here")
print("\n".join(errors) if errors else f"files ok ({len(names)})")
sys.exit(bool(errors))
