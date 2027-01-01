"""两个独立 Git 仓库之间的真实增量、冲突、预览与重复运行测试，全程离线。"""
import contextlib
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import mirror
from test_links import OLD, NEW


class MirrorTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name).resolve()
        self.source, self.target = [root / name for name in ("source", "target")]
        self.addCleanup(patch.stopall)
        patch.dict(os.environ, {"GIT_AUTHOR_NAME": "test", "GIT_AUTHOR_EMAIL": "test@example.test",
                                "GIT_COMMITTER_NAME": "test", "GIT_COMMITTER_EMAIL": "test@example.test",
                                "GITEE_TOKEN": "fixture", "DRY_RUN": "false"}).start()
        for path in [self.source, self.target]:
            mirror.git("init", "--bare", "--initial-branch=main", str(path))
        self.work = root / "work"
        self.work.mkdir()
        self.enterContext(contextlib.chdir(self.work))
        mirror.git("init", "--initial-branch=main")
        patch.object(mirror, "DEST", self.target.as_uri()).start()
        patch.object(mirror, "SOURCE", self.source.as_uri()).start()
        base = self.commit({"README.md": OLD, "README.en.md": "English", "docs/README.ru.md": "Русский",
                            "docs/index.html": '<a data-en="Read" href="book">教程</a>',
                            "versions/v1/README.en.md": "archive", "old.txt": "old"})
        patch.object(mirror, "BASE", base).start()
        local_readme = OLD.replace("assets/community", "assets/01-upload/community").replace(".webp", ".png")
        self.t0 = self.commit({"README.md": "国内教程\n" + local_readme,
                               "docs/START.md": "配网须知\n" + local_readme, "docs/WIRING.md": local_readme,
                               "docs/index.html": '<a href="local">教程</a>',
                               "docs/assets/01-upload/video.mp4": b"video",
                               "docs/README.ru.md": "Русский", "old.txt": "old",
                               "versions/v1/README.en.md": "archive"}, domestic=True)

    def commit(self, contents, domestic=False):
        ref = "refs/heads/local" if domestic else "refs/heads/main"
        dest = mirror.DEST if domestic else mirror.SOURCE
        if domestic:
            mirror.git("read-tree", "--empty")
        for path, value in contents.items():
            if value is None:
                mirror.git("update-index", "--force-remove", path)
                continue
            oid = mirror.blob(value.encode() if isinstance(value, str) else value)
            mirror.git("update-index", "--add", "--cacheinfo", "100644", oid, path)
        tree = mirror.git("write-tree").decode().strip()
        parent = [] if domestic or not hasattr(self, "t0") else ["-p", "HEAD"]
        commit = mirror.git("commit-tree", tree, *parent, "-m", "test").decode().strip()
        mirror.git("update-ref", ref, commit)
        mirror.git("push", dest, ref + ":refs/heads/main")
        if domestic:
            mirror.git("read-tree", "HEAD")
        return commit

    def head(self):
        return mirror.git("--git-dir=" + str(self.target), "rev-parse", "main").decode().strip()

    def test_sync(self):
        current = self.commit({"README.md": NEW, "old.txt": None, "versions/v1/README.en.md": None,
                               "docs/index.html": '<a data-en="Read" href="book">新教程</a>',
                               "docs/assets/community-wechat-qr-source-group5-20270109.webp": b"image",
                               "docs/guides/en.html": "English", "docs/i18n/ru/index.json": "{}",
                               "microduck-hd1910/static/i18n/ru.json": "{}", "docs/说明.md": "中文",
                               ".github/workflows/test.yml": "test", "main.rs": "fn main(){}"})
        with patch.dict(os.environ, {"DRY_RUN": "true"}):
            mirror.main()
        self.assertEqual(self.t0, self.head())
        mirror.main()
        saved = self.head()
        self.assertEqual(mirror.git("rev-parse", saved + "^").decode().strip(), self.t0)
        fs = mirror.tree(saved)
        self.assertEqual(mirror.read(fs["README.md"]).decode(), "国内教程\n" + NEW)
        self.assertEqual(mirror.read(fs["docs/START.md"]).decode(), "配网须知\n" + NEW)
        self.assertEqual(mirror.read(fs["docs/WIRING.md"]).decode(), NEW)
        self.assertEqual(mirror.read(fs["docs/index.html"]).decode(), '<a href="local">新教程</a>')
        self.assertEqual(mirror.read(fs[mirror.STATE]).decode().strip(), current)
        for path in ("docs/assets/01-upload/video.mp4", "versions/v1/README.en.md", "docs/说明.md",
                     "microduck-hd1910/static/i18n/ru.json", "main.rs"):
            self.assertIn(path, fs)
        for path in ("README.en.md", "docs/README.ru.md", "docs/guides/en.html",
                     "docs/i18n/ru/index.json", ".github/workflows/test.yml", "old.txt"):
            self.assertNotIn(path, fs)
        os.environ["GITEE_TOKEN"] = "fixture"
        mirror.main()
        self.assertEqual(saved, self.head())

    def test_local_collision(self):
        self.commit({"docs/START.md": "conflict", "new.txt": "data"})
        with self.assertRaisesRegex(ValueError, "重名"):
            mirror.main()
        self.assertEqual(self.head(), self.t0)

    def test_conflict(self):
        with self.assertRaisesRegex(ValueError, "同一段"):
            mirror.merge("file", b"changed here", b"before", b"changed upstream")

    def test_concurrent_push(self):
        self.commit({"file.txt": "data"})
        real = mirror.git
        def edit(*args, **kwargs):
            if "push" in args:
                other = real("commit-tree", self.t0 + "^{tree}", "-p", self.t0, "-m", "local").decode().strip()
                real("push", mirror.DEST, other + ":refs/heads/main")
            return real(*args, **kwargs)
        with patch.object(mirror, "git", side_effect=edit), self.assertRaises(subprocess.CalledProcessError):
            mirror.main()
        self.assertEqual(real("show", "-s", "--format=%s", self.head()).strip(), b"local")
