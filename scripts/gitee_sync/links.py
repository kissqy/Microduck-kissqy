"""根据 GitHub 中文首页的当前下载区，更新 Gitee 独有教程中的对应字段。"""
import re
from datetime import date

_DOWNLOAD = re.compile(
    r"https://github\.com/kissqy/Microduck-kissqy/releases/download/"
    r"(?P<tag>[\w.-]+)/(?P<file>[\w.-]+?(?:-(?P<console>V\d+)\.zip|-(?P<image>R\d+)\.img\.xz))"
)
_PAN = re.compile(r"https://pan\.baidu\.com/s/[\w-]+(?:\?pwd=([A-Za-z0-9]{4}))?")
_QR = re.compile(r"assets/(community-wechat-qr-source-group\d+-\d{8}\.(?:png|webp|jpe?g))")
_DATE = re.compile(r"\d{4}-\d{2}-\d{2}")
_QR_DATE = re.compile(r"\d{4} *年 *\d{1,2} *月 *\d{1,2} *日前有效")


def _fields(readme: bytes) -> dict[str, str]:
    values = {}
    for line in readme.decode().splitlines():
        assets = list(_DOWNLOAD.finditer(line))
        for i, asset in enumerate(assets):
            kind = "console" if asset["console"] else "image"
            if kind == "console" and "console-studio" not in asset["file"].lower():
                continue
            values.setdefault(kind, asset[kind])
            values.setdefault(kind + "_url", asset[0])
            values.setdefault(kind + "_path", asset["tag"] + "/" + asset["file"])
            values.setdefault(kind + "_file", asset["file"])
            if kind == "console":
                values.setdefault("tag", asset["tag"])
            tail = line[asset.end():assets[i + 1].start() if i + 1 < len(assets) else None]
            pan = _PAN.search(tail)
            if pan:
                values.setdefault(kind + "_pan", pan[0])
                values.setdefault(kind + "_base", pan[0].partition("?")[0])
                code = re.search(r"提取码[\s:：`*]*([a-zA-Z0-9]{4})", tail)
                if pan[1] or code:
                    values.setdefault(kind + "_code", pan[1] or code[1])
        if "发布说明" in line or ("ZERO" in line and "运动内核" in line):
            for name, pattern in (("app", r"ZERO\s*(?:应用\s*)?(V\d+)"),
                                  ("motion", r"运动内核\s*(V\d+)"),
                                  ("tag", r"/releases/tag/(console-studio-v\d+)")):
                match = re.search(pattern, line)
                if match:
                    values.setdefault(name, match[1])
            stamp = _DATE.search(line)
            if stamp:
                d = date.fromisoformat(stamp[0])
                values.setdefault("date", stamp[0])
                values.setdefault("zh_date", f"{d.year} 年 {d.month} 月 {d.day} 日发布")
        qr = _QR.search(line)
        if qr:
            values.setdefault("qr", qr[0])
        expiry = _QR_DATE.search(line)
        if expiry and "群" in line:
            values.setdefault("expiry", expiry[0])
    return values


def replacements(old_readme: bytes, new_readme: bytes) -> dict[str, str]:
    """仅更新前后都有的字段，同一个旧值若有多个不同去向则不猜测。"""
    old, new = _fields(old_readme), _fields(new_readme)
    targets = {}
    for key in old.keys() & new.keys():
        targets.setdefault(old[key], set()).add(new[key])
    rules = {a: next(iter(v)) for a, v in targets.items() if len(v) == 1 and a not in v}
    if old.get("qr") in rules:
        # 早期国内镜像将粘贴的群码保存在 01-upload，文件格式也可能不同。
        basename = old["qr"].split("/")[-1].rsplit(".", 1)[0]
        for suffix in ("png", "webp", "jpg", "jpeg"):
            rules[f"assets/01-upload/{basename}.{suffix}"] = new["qr"]
    return rules


def _pattern(key: str) -> str:
    escaped = re.escape(key)
    if re.fullmatch(r"R\d+", key):
        # 硬件清单里的 R4、R5 等为电阻位号，不能作为系统镜像版本更新。
        before = ("镜像", "镜像为", "新刷", "刷入", "先刷", "刷完", "写入", "刚刷", "刷卡图文教程 ·",
                  "网盘下载", "百度网盘下载", "flash", "flashing")
        left = "|".join(f"(?<={x})|(?<={x} )" for x in before)
        right = (r"系统镜像|镜像|刷卡|配网|热点|开机|卡首次|· 配网|/ R\d+ 配网|会先尝试|刷在 ZERO|"
                 r"(?:system )?image|\.img\.xz|on Baidu")
        return rf"(?:(?:{left}){escaped}(?![.-]\d)|{escaped}(?= *(?:{right})))"
    if re.fullmatch(r"[A-Za-z0-9]{4}", key) and not re.fullmatch(r"V\d+", key):
        prefixes = ("pwd=", "提取码", "提取码 ", "提取码 `", "提取码：", "提取码： ",
                    "提取码: ", "提取码：`", "code ", "Code ")
        return "(?:" + "|".join(f"(?<={x})" for x in prefixes) + ")" + escaped
    if key.startswith("https://pan.baidu.com/s/"):
        return escaped + "(?!-)"
    if _DATE.fullmatch(key):
        return rf"{escaped}(?=[^\r\n]{{0,120}}(?:ZERO|运动内核))|(?<=发布说明 · ){escaped}"
    if key.startswith("console-studio-") and "/" not in key:
        return r"(?<!/download/)" + escaped
    return escaped


def apply(data: bytes, rules: dict[str, str]) -> bytes:
    """一次扫描，长链接优先，避免新版本号或新提取码再次命中旧规则。"""
    if not rules:
        return data
    pattern = "|".join(_pattern(k) for k in sorted(rules, key=len, reverse=True))
    return re.sub(r"(?<![a-zA-Z0-9_])(?:" + pattern + r")(?![a-zA-Z0-9_])",
                  lambda match: rules[match[0]], data.decode()).encode()
