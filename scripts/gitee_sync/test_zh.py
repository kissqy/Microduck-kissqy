"""中文镜像的文件范围、链接和页面交互回归测试。"""
import json
import unittest

import zh


def render(path, source):
    encoded = zh.convert(path, source.encode())
    if zh.convert(path, encoded) != encoded:
        raise AssertionError(f"重复转换结果不同 {path}")
    return encoded.decode()


class ChineseMirrorTest(unittest.TestCase):
    def test_excluded_documents(self):
        for path in (
            "README.en.md", "START-HERE.ru.md", "docs/README.ru.md",
            "docs/console-v315/en.html", "docs/guides/ru.html", "docs/i18n/companion.js",
            "docs/i18n/ru/home.json", "docs/assets/video-getting-started.en.svg",
            "hardware/3d-print-frankenduck/STP/README.ru.md",
            "microduck-hd1910/firmware/console/USER-GUIDE.en.md",
        ):
            self.assertEqual(zh.classify(path), "skip", path)

    def test_preserved_files(self):
        for path in (
            "LICENSE", "versions/v167/README.en.md", "docs/vendor/en.html",
            "microduck-hd1910/firmware/console/THIRD_PARTY_NOTICES.en.md",
            "microduck-hd1910/firmware/console/licenses/THREE-MIT.txt",
            "microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.en.md",
            "microduck-hd1910/firmware/console/static/lang/en.js",
            "microduck-hd1910/training-console/i18n/ru.json",
            "scripts/render-build-guides.py", "docs/assets/community-wechat-qr.webp",
        ):
            self.assertEqual(zh.classify(path), "copy", path)
            self.assertEqual(zh.convert(path, b"\xff"), b"\xff")

    def test_links_beside_the_picker(self):
        source = ("**简体中文** | [English](README.en.md) | [Русский](README.ru.md) · "
                  "[国内仓库](https://gitee.com/x/y)\n\n# 下载\n"
                  "[R4](https://pan.baidu.com/s/example?pwd=abcd)")
        self.assertEqual(render("README.md", source), source.split(" · ", 1)[1])
        self.assertEqual(render("docs/README.md", "**简体中文** | [English](README.en.md)\n\n# 中文"), "# 中文")
        start = ("中文：START-HERE.txt\r\nEnglish: /START-HERE.en.md\r\n"
                 "Русский: /START-HERE.ru.md\r\n\r\n快速开始")
        self.assertEqual(render("START-HERE.txt", start), "快速开始")

    def test_page(self):
        source = (
            '<html lang="zh-CN"><link rel="alternate" href="en.html" hreflang="en">'
            '<script type="module" src="../i18n/companion.js?v=1"></script>'
            '<script type="application/ld+json">{"inLanguage": ["zh-CN", "en"]}</script>'
            '<select data-language-toggle><option>English</option></select>'
            '<a href="?lang=ru" data-russian-switch>Русский</a>'
            '<a href="../guides/en.html"><strong>Guide</strong> →</a>'
            '<a href="../build/start.html#flash" data-en="Flash &amp; boot">刷卡</a>'
            '<select id="model"><option>舵机</option></select>'
            '<template id="training-demo-source">&lt;button&gt;</template>'
            '<script src="../site.js"></script></html>'
        )
        page = render("docs/topics/index.html", source)
        self.assertEqual(page, (
            '<html lang="zh-CN"><script type="application/ld+json">{"inLanguage": "zh-CN"}</script>'
            '<a href="../build/start.html#flash">刷卡</a>'
            '<select id="model"><option>舵机</option></select>'
            '<template id="training-demo-source">&lt;button&gt;</template>'
            '<script src="../site.js"></script></html>'
        ))
        with self.assertRaises(ValueError):
            render("docs/index.html", '<select class="language-toggle"><main>中文</main>')

    def test_keep_navigation_and_demo(self):
        source = ("navigation();const originals=new WeakMap();const summaries=[];"
                  "const selector=document.querySelector('[data-language-toggle]');"
                  "selector.addEventListener('change', applyLanguage);applyLanguage(language);"
                  "loadTraining();openTarget();")
        result = render("docs/site.js", source)
        self.assertEqual(result, "navigation();loadTraining();openTarget();")
        with self.assertRaises(ValueError):
            render("docs/site.js", "const el=document.querySelector('[data-language-toggle]');")

    def test_preserve_domestic_cleanup(self):
        source = "document.documentElement.lang='zh-CN';document.querySelector('[data-language-toggle]')?.remove();"
        self.assertEqual(render("docs/site.js", source), source)
        with self.assertRaises(ValueError):
            render("docs/site.js", source + "use('[data-language-toggle]');")

    def test_sitemap_and_shopping(self):
        en = "<url><loc>https://example.org/guides/en.html</loc><image:image/></url>"
        cn = "<url><loc>https://example.org/guides/</loc></url>"
        self.assertEqual(render("docs/sitemap.xml", cn + en + cn), cn * 2)
        source = '{"items":[{"unit":"个","unitEn":"pc","subtotalCents":100,"id":"part-01"}]}'
        self.assertEqual(json.loads(render("docs/build/data.json", source)),
                         {"items": [{"unit": "个", "subtotalCents": 100, "id": "part-01"}]})


if __name__ == "__main__":
    unittest.main()
