#!/usr/bin/env python3
"""Restore V340 runtime resources from the matching official console ZIP."""
import argparse
import hashlib
import json
from pathlib import Path
import zipfile


ROOT = Path(__file__).resolve().parent
ZIP_SHA256 = "9106f5e124b4eaad3a45eb10922471642981a61f48c7c1c2b55b38861cd0bc86"
ZIP_ROOT = "kissqyduck-Console-Studio-V340/"


def restore(archive):
    digest = hashlib.sha256()
    with archive.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
        if digest.hexdigest() != ZIP_SHA256:
            raise ValueError("请选择 V340 正式发布的运行 ZIP，文件的 SHA-256 不匹配。")
        manifest = json.loads((ROOT / "RESOURCE-MANIFEST.json").read_text(encoding="utf-8"))
        with zipfile.ZipFile(stream) as release:
            for name, entry in manifest.items():
                target = (ROOT / name).resolve()
                if ROOT not in target.parents:
                    raise ValueError(f"运行资源路径无效：{name}")
                data = release.read(ZIP_ROOT + name)
                if len(data) != entry["bytes"] or hashlib.sha256(data).hexdigest() != entry["sha256"]:
                    raise ValueError(f"运行资源校验失败：{name}")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
    print(f"已恢复 {len(manifest)} 个 V340 运行资源。")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runtime_zip", type=Path, help="kissqyduck-Console-Studio-V340.zip")
    restore(parser.parse_args().runtime_zip)
