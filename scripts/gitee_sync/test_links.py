"""下载区更新和国内独有内容保护。"""
import unittest

from links import apply, replacements

BASE = "https://github.com/kissqy/Microduck-kissqy/releases"
DISK = "https://pan.baidu.com/s/"
OLD = f"""[下载 V490 中控 ZIP]({BASE}/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [百度网盘 · 提取码 emqb]({DISK}1Console?pwd=emqb)
| 给新 TF 卡刷系统 | [下载 R4 系统镜像]({BASE}/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [百度网盘 · 提取码 k9wc]({DISK}1Image?pwd=k9wc) |
**[V490 发布说明]({BASE}/tag/console-studio-v490) · 2027-01-01 · ZERO 应用 V198 · 运动内核 V157**
<a href="docs/assets/community-wechat-qr-source-group5-20270102.webp">五群二维码在 2027 年 1 月 9 日前有效</a>
"""
NEW = (OLD.replace("V490", "V491").replace("v490", "v491").replace("R4", "R5")
       .replace("k9wc", "9999").replace("1Image", "1NewImage").replace("emqb", "abcd")
       .replace("V198", "V200").replace("V157", "V158").replace("2027-01-01", "2027-01-10")
       .replace("20270102", "20270109").replace("1 月 9 日前", "1 月 16 日前"))
RULES = replacements(OLD.encode(), NEW.encode())


class DownloadTest(unittest.TestCase):
    def update(self, text):
        return apply(text.encode(), RULES).decode()

    def test_round_trip_and_no_cascade(self):
        self.assertEqual(self.update(OLD), NEW)
        self.assertEqual(self.update(NEW), NEW)
        self.assertEqual(replacements(OLD.encode(), OLD.encode()), {})
        self.assertEqual(apply(b"V490 V491", {"V490": "V491", "V491": "V492"}), b"V491 V492")

    def test_gitee_fields(self):
        source = """[刷卡图文教程](docs/START.md#烧录系统镜像) · R4 镜像
中控 V490，确认 ZERO V198 和运动内核 V157
https://gitee.com/kissqy/microduck-kissqy/releases/tag/console-studio-v490
kissqyduck-zero4w-R4.img.xz 和 kissqyduck-Console-Studio-V490.zip
百度网盘（提取码 `k9wc`） https://pan.baidu.com/s/1Image
2027 年 1 月 1 日发布的 V490 配套 ZERO 应用 V198
docs/assets/01-upload/community-wechat-qr-source-group5-20270102.png
../assets/01-upload/community-wechat-qr-source-group5-20270102.png
"""
        self.assertEqual(self.update(source), """[刷卡图文教程](docs/START.md#烧录系统镜像) · R5 镜像
中控 V491，确认 ZERO V200 和运动内核 V158
https://gitee.com/kissqy/microduck-kissqy/releases/tag/console-studio-v491
kissqyduck-zero4w-R5.img.xz 和 kissqyduck-Console-Studio-V491.zip
百度网盘（提取码 `9999`） https://pan.baidu.com/s/1NewImage
2027 年 1 月 10 日发布的 V491 配套 ZERO 应用 V200
docs/assets/community-wechat-qr-source-group5-20270109.webp
../assets/community-wechat-qr-source-group5-20270109.webp
""")

    def test_unrelated_text(self):
        source = """R2, R3, R4, R5 和 **R4**<br>0R / MUTE high
已有 R3 可用原卡升级。硬件 R4、V4900、V1985、R40 镜像、IV490、数字 490 和 157。
2027-01-01 发布元旦皮肤，k9wc emqb，提取码 k9wcx
assets/01-upload/author-support-qr.jpg
https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v4900
"""
        self.assertEqual(self.update(source), source)

    def test_console_only_keeps_previous_image_download(self):
        new = OLD.replace("v490/kissqyduck-Console", "v491/kissqyduck-Console")
        new = new.replace("V490", "V491").replace("tag/console-studio-v490", "tag/console-studio-v491")
        self.assertEqual(apply(OLD.encode(), replacements(OLD.encode(), new.encode())), new.encode())

    def test_disk_only(self):
        changed = OLD.replace("1Image", "1ImageNEW").replace("k9wc", "zz89")
        self.assertEqual(apply(OLD.encode(), replacements(OLD.encode(), changed.encode())), changed.encode())
        self.assertEqual(replacements(OLD.encode(), b"# Welcome"), {})


if __name__ == "__main__":
    unittest.main()
