"""在 Gitee 自己的 main 上合并 GitHub 的增量。只读对象，绝不执行目标仓库的代码。"""
from __future__ import annotations

import os
from pathlib import Path
import re
import subprocess
import tempfile

import links
import zh

# 两站 R4、V490 与五群码已人工对齐的 GitHub 提交。首次运行不能用两个仓库直接求差。
BASE = "849bf6a3f42fff7fa65867aa16a6fdf18e3a8e12"
SOURCE = "https://github.com/kissqy/Microduck-kissqy.git"
DEST = "https://kissqy@gitee.com/kissqy/microduck-kissqy.git"
STATE = ".gitee/github-main"
GUIDES = {"docs/START.md", "docs/WIRING.md"}
TEMPLATES = {"scripts/first_connection_content.py", "scripts/render-build-guides.py"}
EXCLUDE = (".github/", ".gitee/", "scripts/gitee_sync/", "docs/assets/01-upload/")


def git(*args, data=None, env=None):
    return subprocess.run(["git", *args], input=data, stdout=subprocess.PIPE,
                          check=True, env=env).stdout


def tree(rev):
    entries = {}
    for row in git("ls-tree", "-rz", rev).split(b"\0"):
        if row:
            meta, name = row.split(b"\t", 1)
            mode, kind, sha = meta.decode().split()
            entries[name.decode()] = (mode, sha)
    return entries


def read(entry):
    return git("cat-file", "blob", entry[1])


def blob(data):
    return git("hash-object", "-w", "--stdin", data=data).decode().strip()


def merge(path, local, base, fresh):
    """保留国内版独立的导航、图片和视频。长行网页使用标签和词组作第二次合并。"""
    if local == base or local == fresh:
        return fresh
    if base == fresh:
        return local
    with tempfile.TemporaryDirectory() as directory:
        names = [Path(directory, key) for key in ("local", "base", "fresh")]
        for split in (False, True):
            for file, value in zip(names, (local, base, fresh)):
                if split:
                    # 每个片段独占一行。十六进制保持换行与任意 Unicode 字符完全可逆。
                    pieces = re.findall(r'[\w\u3400-\u9fff]+|[ \t]+|[^\w \t]', value.decode())
                    value = b"".join(x.encode().hex().encode() + b"\n" for x in pieces)
                file.write_bytes(value)
            result = subprocess.run(["git", "merge-file", "-p", *names], stdout=subprocess.PIPE)
            if not result.returncode:
                return bytes.fromhex(result.stdout.decode()) if split else result.stdout
    raise ValueError(f"两站同时改动了同一段，请核对 {path}，本次未推送")


def build(old, new, target):
    """返回目标树的增删改。原先不在源仓库的本地文件不会被批量移除。"""
    rules = links.replacements(read(old["README.md"]), read(new["README.md"]))
    edits = {}
    for path in sorted(set(old) | set(new) | set(target)):
        if path.startswith(EXCLUDE) or path in {".gitmodules", ".gitattributes"}:
            continue
        before, after, here = old.get(path), new.get(path), target.get(path)
        kind = zh.classify(path)
        if kind == "skip":
            if here and (before or after):
                edits[path] = None
            continue
        if path in GUIDES and here and not before and not after:
            if rules:
                raw = read(here)
                changed = links.apply(raw, rules)
                if changed != raw:
                    edits[path] = (here[0], blob(changed))
            continue
        if before == after:
            # 首次运行清理遗留入口，后续只在首页版本字段变化时同步当前文档。
            if here and after and kind == "text" and (STATE not in target or rules):
                raw = read(here)
                data = zh.convert(path, raw) if STATE not in target else raw
                if rules and (path in ("docs/index.html", "docs/build/start.html",
                                      "docs/build/wiring.html", "docs/guides/index.html",
                                      "docs/README.md", "docs/MICRODUCK-BUILD-GUIDE.md",
                                      "docs/MICRODUCK-FAQ.md", "docs/REPOSITORY-LAYOUT.md",
                                      "START-HERE.txt", "versions/README.md", "microduck-hd1910/README.md")):
                    data = links.apply(data, rules)
                if data != raw:
                    edits[path] = (here[0], blob(data))
            continue
        if any(entry and entry[0] not in ("100644", "100755") for entry in (before, after, here)):
            raise ValueError(f"非常规文件需单独核对 {path}")
        if not after:
            # 改过的本地版本及独立历史归档均保留。
            if here and not path.startswith("versions/v") and (
                    here == before or (kind == "text" and read(here) == zh.convert(path, read(before)))):
                edits[path] = None
            continue
        if kind == "text" or path in TEMPLATES:
            fresh = zh.convert(path, read(after))
            if here and before:
                base = zh.convert(path, read(before))
                local = zh.convert(path, read(here))
                if base == fresh:
                    continue
                # 先对齐同一版本的常见字段，防止网盘链接与本地教程锚点在同一行发生冲突。
                if rules:
                    base, local = links.apply(base, rules), links.apply(local, rules)
                fresh = merge(path, local, base, fresh)
            elif here and read(here) != fresh:
                raise ValueError(f"新增路径与 Gitee 现有文件重名，请核对 {path}")
            candidate = (after[0], blob(fresh))
        else:
            if here and here != before and here != after:
                raise ValueError(f"Gitee 独立修改了 {path}，请核对后同步")
            candidate = after
        if candidate != here:
            edits[path] = candidate
    return edits


def prepare(base, source, destination, index):
    target = tree(destination)
    edits = build(tree(base), tree(source), target)
    if not edits and STATE in target:
        return None
    edits[STATE] = ("100644", blob((source + "\n").encode()))
    # 使用独立 index。来自 Gitee 的 .gitattributes、钩子和路径均不会接触工作区。
    env = dict(os.environ, GIT_INDEX_FILE=str(index))
    git("read-tree", destination, env=env)
    entries = []
    for path, update in sorted(edits.items(), key=lambda kv: kv[1] is not None):
        mode, sha = update or ("0", "0" * 40)
        entries.append(f"{mode} {sha}\t{path}\0".encode())
        print("更新" if update else "移除", repr(path))
    git("update-index", "-z", "--index-info", data=b"".join(entries), env=env)
    result = git("write-tree", env=env).decode().strip()
    if result == git("rev-parse", destination + "^{tree}").decode().strip():
        return None
    return result


def main():
    token = os.environ.pop("GITEE_TOKEN", "")
    publish = bool(token) and os.environ.get("DRY_RUN") != "true"
    with tempfile.TemporaryDirectory() as tmp:
        ask = Path(tmp, "askpass")
        ask.write_text('#!/bin/sh\ncase "$1" in *Password*) printf "%s\\n" "$GITEE_TOKEN";; *) exit 1;; esac\n')
        ask.chmod(0o700)
        # 凭据只交给固定的 Gitee 远端。URL、仓库配置、命令行和日志均不带令牌。
        env = dict(os.environ, LC_ALL="C", GIT_TERMINAL_PROMPT="0")
        if token:
            env.update(GIT_ASKPASS=str(ask), GITEE_TOKEN=token)
        def remote(*args):
            return git("-c", "credential.helper=", "-c", "http.followRedirects=false", *args, env=env)

        remote("fetch", "--no-tags", "--depth=1", DEST, "refs/heads/main")
        destination = git("rev-parse", "FETCH_HEAD").decode().strip()
        source = git("rev-parse", "HEAD").decode().strip()
        record = tree(destination).get(STATE)
        base = read(record).decode().strip() if record else BASE
        if not re.fullmatch("[0-9a-f]{40}", base):
            raise ValueError("Gitee 上的同步记录格式错误")
        if base != source:
            git("fetch", "--no-tags", "--depth=1", SOURCE, base)
        result = prepare(base, source, destination, Path(tmp, "index"))
        print(f"GitHub {base[:10]} → {source[:10]}，Gitee 当前版本 {destination[:10]}")
        if not publish:
            print("只预览了变更，未写入 Gitee。" if token else "::warning::缺少 GITEE_TOKEN，只预览了变更。")
            return
        # 同步期间源分支又有新提交时，留给后续排队的任务合并，避免旧任务回写。
        current = git("ls-remote", SOURCE, "refs/heads/main").split()[0].decode()
        if current != source:
            print("主分支已更新，改由新任务合并最新版本。")
            return
        if not result:
            print("中文版已是最新，无需提交。")
            return
        commit = git("-c", "user.name=Microduck Sync", "-c",
                     "user.email=41898282+github-actions[bot]@users.noreply.github.com",
                     "commit-tree", result, "-p", destination, "-m",
                     f"同步 GitHub 中文版 {source[:12]}").decode().strip()
        # 无强推、无标签推送；Gitee 发生并发修改时由服务器拒绝。
        remote("push", DEST, commit + ":refs/heads/main")
        if remote("ls-remote", DEST, "refs/heads/main").split()[0].decode() != commit:
            raise RuntimeError("Gitee 分支回读不一致，请检查是否有其他提交")
        print("Gitee 中文版已同步并回读确认", commit)


if __name__ == "__main__":
    main()
