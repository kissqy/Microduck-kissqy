"""Check the saved excerpts without networking. Optionally compare an existing local Git checkout."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent

def require(test, message):
    if not test:
        raise SystemExit("FAIL: " + message)

def sha256(data):
    return hashlib.sha256(data).hexdigest()

def read(name):
    return json.loads((HERE / name).read_text(encoding="utf-8"))

def verify():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--repo", nargs=2, metavar=("OWNER/REPO", "LOCAL_PATH"), action="append", default=[])
    args = cli.parse_args()
    checks = (HERE / "SHA256SUMS").read_text(encoding="utf-8").splitlines()
    paths = {row.split("  ", 1)[1]: row.split("  ", 1)[0] for row in checks}
    require(set(paths) == {"source-excerpts.json", "commit-lines.json", "verify.py", "README.md", ".gitattributes"}, "manifest")
    for name, expected in paths.items():
        require(sha256((HERE / name).read_bytes()) == expected, name)
    evidence = read("source-excerpts.json")
    changes = read("commit-lines.json")
    refs = {}
    pieces = 0
    for rec in evidence["files"]:
        key = (rec["repository"], rec["commit"], rec["path"])
        for part in rec["excerpts"]:
            b = part["text"].encode("utf-8")
            require(sha256(b) == part["sha256"], part["url"])
            require(len(b.splitlines()) == part["end"] - part["start"] + 1, part["url"])
            for i, line in enumerate(b.splitlines(), part["start"]):
                require(refs.setdefault((*key, i), line) == line, part["url"])
            pieces += 1
    linked = 0
    for diff in changes["diffs"]:
        for row in diff["selected_lines"]:
            old = row["old_line"] is not None
            line = row["old_line"] if old else row["new_line"]
            rev = diff["parent" if old else "commit"]
            key = (diff["repository"], rev, diff["path"], line)
            if key in refs:
                require(row["original_patch_line"].encode() == (b"-" if old else b"+") + refs[key], str(key))
                linked += 1
    weights = [f for f in evidence["binaries"] if "kick_left" in f["path"]]
    require(len(weights) == 5 and len({(f["git_blob"], f["sha256"], f["bytes"]) for f in weights}) == 1, "kick_left")
    require(weights[0]["sha256"] == evidence["metadata"]["reference_sha256"], "right kick reference")
    require(pieces == 82 and linked >= 24, "missing excerpts")
    print(f"OK: {len(paths)} saved files, {pieces} excerpts, {linked} cross-checked patch lines")
    print("Offline checks cover saved data only. Compare SHA256SUMS with the pinned commit.")
    for name, local in args.repo:
        count = 0
        for rec in evidence["files"] + evidence["binaries"]:
            if rec.get("repository", rec.get("repo")) != name:
                continue
            rev = rec["commit"] + ":" + rec["path"]
            buf = subprocess.check_output(["git", "--no-replace-objects", "-C", local, "cat-file", "blob", rev])
            require(len(buf) == rec["bytes"] and sha256(buf) == rec["sha256"], rev)
            raw = ("blob %d\0" % len(buf)).encode() + buf
            require(hashlib.sha1(raw).hexdigest() == rec["git_blob"], rev)
            lines = buf.splitlines(keepends=True)
            for part in rec.get("excerpts", []):
                require(b"".join(lines[part["start"]-1:part["end"]]) == part["text"].encode(), part["url"])
            count += 1
        require(count > 0, "no records for " + name)
        print(f"OK: {count} Git objects for {name}")

if __name__ == "__main__":
    verify()
