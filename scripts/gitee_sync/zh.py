"""导出 Gitee 中文文档，保留程序自身的语言资源。"""
import json
import re
from html.parser import HTMLParser
from pathlib import PurePosixPath


_TRANSLATED = re.compile(r"(?:^|[._-])(?:en(?:-us)?|ru(?:-ru)?)\.(?:md|txt|html|svg)$")
_LEGAL = re.compile(r"(?:^|[._-])(?:licen[sc]es?|copying|copyright|legal|notices?|third[._-]?party|rights)(?:[._-]|$)")
_SPECIAL = {"docs/site.js", "docs/site-routes.js", "docs/sitemap.xml", "docs/build/data.json"}


def classify(path: str) -> str:
    """skip 排除翻译，text 转换文档，copy 原样保留源码、授权和版本归档。"""
    name = PurePosixPath(path.lower())
    dirs = name.parts[:-1]
    if dirs and dirs[0] not in {"docs", "hardware", "microduck-hd1910"}:
        return "text" if path == "versions/README.md" else "copy"
    if set(dirs) & {"vendor", "_vendor", "node_modules", "licenses", "licences", "third_party"}:
        return "copy"
    if _LEGAL.search(name.name):
        return "copy"
    if path.startswith("docs/i18n/"):
        return "skip"
    if set(dirs) & {"i18n", "locales", "translations", "static"}:
        return "copy"
    if not dirs or dirs[0] == "docs":
        if len(dirs) > 1 and dirs[1] in {"en", "ru"}:
            return "skip"
        if name.suffix in {".html", ".svg"}:
            if _TRANSLATED.search(name.name):
                return "skip"
            return "text" if name.suffix == ".html" else "copy"
    if name.suffix in {".md", ".txt"} and _TRANSLATED.search(name.name):
        return "skip"
    if name.suffix == ".md" or name.name in {"start-here.txt", "publication-note.txt"}:
        return "text"
    return "text" if path in _SPECIAL else "copy"


# 语言入口后还可能跟着国内仓库或网页版链接。
_PICKER = re.compile(
    r"(?m)^\*\*(?:简体中文|中文|原文 / Original)\*\*"
    r"(?:[ \t]*\|[ \t]*\[(?:English|Русский)\]\([^)]+\))+"
    r"(?:[ \t]*[·|][ \t]*|[ \t]*(?:\r?\n(?:\r?\n)?|$))"
)
_TXT_LANG = re.compile(r"(?m)^(?:English|Русский)[:：][^\r\n]*\.(?:en|ru)\.md[ \t]*\r?\n")
_FOREIGN = re.compile(r"(?:^|[/.])(?:en|ru)\.(?:html|md)(?:$|[#?])|[?&]lang=(?:en|ru)(?:$|[&#])", re.I)
_TRANSLATION = re.compile(r"""\s+data-(?:en|ru)\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)""", re.I)


class _Page(HTMLParser):
    """在原文上按标签位置修改，保留内嵌脚本、模板、实体和换行。"""

    def __init__(self, source):
        super().__init__(convert_charrefs=False)
        self.starts = [0] + [m.end() for m in re.finditer("\n", source)]
        self.source = source
        self.pieces = []
        self.pos = 0
        self.drop = None

    def start_index(self):
        line, column = self.getpos()
        return self.starts[line - 1] + column

    def handle_starttag(self, tag, attrs):
        if self.drop or tag not in {"link", "script", "select", "a"} and not any(
            k in {"data-en", "data-ru"} for k, _ in attrs
        ):
            return
        attr = dict(attrs)
        remove = (
            tag == "select" and ("data-language-toggle" in attr or
                                 "language-toggle" in (attr.get("class") or "").split())
            or tag in {"link", "a"} and (
                "data-russian-switch" in attr or attr.get("hreflang") in {"en", "ru"}
                or _FOREIGN.search(attr.get("href") or "")
            )
            or tag == "script" and re.search(r"(?:^|/)i18n/(?:companion|russian)\.js\b", attr.get("src") or "")
        )
        raw = self.get_starttag_text()
        start = self.start_index()
        self.pieces.append(self.source[self.pos:start])
        self.pos = start + len(raw)
        if remove:
            if tag != "link" and not raw.endswith("/>"):
                self.drop = tag
        else:
            self.pieces.append(_TRANSLATION.sub("", raw))

    def handle_endtag(self, tag):
        if self.drop == tag:
            self.pos = self.source.index(">", self.start_index()) + 1
            self.drop = None

    def render(self):
        self.feed(self.source)
        self.close()
        if self.drop:
            raise ValueError(f"语言入口标签未闭合 <{self.drop}>")
        page = "".join(self.pieces) + self.source[self.pos:]
        return re.sub(r'("inLanguage"\s*:\s*)\[\s*"zh-CN"(?:\s*,\s*"(?:en|ru)")+\s*\]',
                      r'\1"zh-CN"', page)


def _site_js(source):
    # 移除选择器后继续运行 applyLanguage 会中断后续的锚点跳转和训练演示。
    # 国内版用一行 remove() 兜底清除旧缓存中的菜单，它本身没有语言切换逻辑。
    local_cleanup = "document.querySelector('[data-language-toggle]')?.remove();"
    if (local_cleanup in source and "data-language-toggle" not in source.replace(local_cleanup, "")
            and "microduck-site-language" not in source and "i18n/russian.js" not in source):
        return source
    if "data-language-toggle" in source or "microduck-site-language" in source:
        begin = source.find("const originals=new WeakMap();")
        end = source.find("applyLanguage(language);")
        if begin < 0 or end < begin or "const summaries=" not in source[begin:end]:
            raise ValueError("docs/site.js 语言切换结构已变化，请核对中文页面转换")
        source = source[:begin] + source[end + len("applyLanguage(language);"):]
    source = source.replace("+(new URLSearchParams(location.search).get('lang')==='ru'?'?lang=ru':'')", "")
    source = re.sub(r"(?m)^ +link\.dataset\.en = english;\r?\n", "", source)
    source = source.replace("strings[html.lang.split('-')[0]] || strings.zh", "strings.zh")
    source = re.sub(r"(?m)^ +(?:en|ru): \['(?:Theme|Тема)'[^\n]*\n", "", source)
    if "i18n/russian.js" in source or "data-language-toggle" in source:
        raise ValueError("docs/site.js 仍依赖语言选择器或翻译脚本")
    return source


def _shopping(fields):
    # 只去掉展示用的翻译字段，保留型号、价格等真实数据。
    return {k: v for k, v in fields.items()
            if not re.fullmatch(r"(?:name|spec|note|unit|title|description|label|standalone|replaced)(?:En|Ru)", k)}


def convert(path: str, data: bytes) -> bytes:
    """调用方须按 classify 排除 skip 路径。此处只转换展示文档。"""
    if classify(path) != "text":
        return data
    s = data.decode("utf-8")
    if path == "docs/site.js":
        s = _site_js(s)
    elif path == "docs/site-routes.js":
        s = s.replace("path.endsWith('/en.html')?'lang=en':''", "''")
    elif path == "docs/sitemap.xml":
        s = re.sub(r"<url>\s*<loc>[^<]*/(?:en|ru)\.html</loc>.*?</url>\s*", "", s, flags=re.S)
    elif path == "docs/build/data.json":
        items = json.loads(s, object_hook=_shopping)
        s = json.dumps(items, ensure_ascii=False, indent=2) + "\n"
    elif path.lower().endswith(".html"):
        s = _Page(s).render()
    else:
        s = _PICKER.sub("", s).replace("[网页版 / Web edition]", "[网页版]")
        if path.endswith(".txt"):
            s = _TXT_LANG.sub("", s)
            s = re.sub(r"^中文：(?:START-HERE|PUBLICATION-NOTE)\.txt\r?\n(?:\r?\n)?", "", s)
    return s.encode("utf-8")
