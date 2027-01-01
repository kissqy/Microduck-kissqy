"""将已公开的 GitHub 正式版中文说明同步到 Gitee，附件由维护者单独上传。"""

import http.client
import json
import os
import re
from urllib.parse import quote


GITHUB = "kissqy/Microduck-kissqy"
GITEE = "kissqy/microduck-kissqy"
CHINESE = re.compile(r"[\u3400-\u9fff]")
LANGUAGE = re.compile(r"^(?:[🇺🇸🇬🇧🇷🇺\s*]*)(?:English|Русский|EN|RU|英文版?|俄文版?)(?:\b|\s|$)", re.I)


def api(site, suffix, *, method="GET", data=None, missing_ok=False):
    # 固定主机，凭据只放在对应主机的请求头，不跟随重定向。
    if site == "github":
        host, base = "api.github.com", f"/repos/{GITHUB}/releases"
        token, scheme = os.environ.get("GITHUB_TOKEN"), "Bearer"
    else:
        host, base = "gitee.com", f"/api/v5/repos/{GITEE}/releases"
        token, scheme = os.environ["GITEE_TOKEN"], "token"
    headers = {"User-Agent": "microduck-gitee-sync", "Accept": "application/json"}
    if token:
        headers["Authorization"] = f"{scheme} {token}"
    payload = None
    if data is not None:
        headers["Content-Type"] = "application/json; charset=utf-8"
        payload = json.dumps(data, ensure_ascii=False).encode()
    conn = http.client.HTTPSConnection(host, timeout=30)
    try:
        conn.request(method, base + suffix, body=payload, headers=headers)
        response = conn.getresponse()
        if response.status == 404 and missing_ok:
            return None
        if not 200 <= response.status < 300:
            raise RuntimeError(f"{site} 发行版接口 {method} 返回 HTTP {response.status}")
        if method == "GET":
            obj = json.load(response)
            if not isinstance(obj, dict) or not obj.get("tag_name"):
                raise RuntimeError(f"{site} 返回的发行版不完整")
            return obj
    except (OSError, http.client.HTTPException, ValueError) as exc:
        raise RuntimeError(f"{site} 发行版接口失败（{type(exc).__name__}）") from None
    finally:
        conn.close()


def normalize(text):
    return (text or "").replace("\r\n", "\n").strip()


def chinese_notes(body):
    """识别独立翻译章节和语言导航，保留中文说明中的命令、型号和文件名。"""
    result = []
    foreign_depth = None
    for line in normalize(body).splitlines():
        if re.search(r"\[(?:English|Русский|EN|RU)\]\(", line, re.I):
            line = re.sub(r"\[(?:English|Русский|EN|RU)\]\([^)]*\)", "", line, flags=re.I)
            line = line.strip(" \t|·/—")
            if not line or re.fullmatch(r"(?:简体)?中文", line):
                continue
        heading = re.match(r"^\s*(#{1,6})\s+(.+)", line)
        if heading:
            depth = len(heading[1])
            if LANGUAGE.match(heading[2]):
                foreign_depth = min(foreign_depth or depth, depth)
            elif foreign_depth and depth <= foreign_depth and CHINESE.search(heading[2]):
                foreign_depth = None
        elif LANGUAGE.match(line.strip()) and not CHINESE.search(line):
            foreign_depth = 1
        if not foreign_depth:
            result.append(line)
    return "\n".join(result).strip()


def notes_for_gitee(source, existing):
    tag = quote(source["tag_name"], safe="")
    body = chinese_notes(source.get("body"))
    if not CHINESE.search(body):
        return None

    github_url = f"https://github.com/{GITHUB}/releases/tag/{tag}"
    body = body.replace("在本页底部的 **Assets** 中按需下载。", f"可前往 [GitHub 发行页]({github_url}) 下载附件。")
    # 只保留本版本的 Gitee 直链，不从旧说明抄回已被替换的网盘地址。
    prefix = f"https://gitee.com/{GITEE}/releases/download/{tag}/"
    links = re.findall(re.escape(prefix) + r"""[^\s<>"')\]，。]+""", existing.get("body") or "")
    extra = [f"[Gitee 下载附件]({u})" for u in dict.fromkeys(links) if u not in body]
    upload_prefix = f"https://github.com/{GITHUB}/releases/download/{tag}/"
    for asset in source.get("assets", []):
        url = asset.get("browser_download_url", "")
        if asset.get("state") != "uploaded" or not url.startswith(upload_prefix) or url in body:
            continue
        name = url.removeprefix(upload_prefix)
        if re.fullmatch(r"[\w.+%-]+", name):
            extra.append(f"[GitHub 下载 {name}]({url})")
    if github_url not in body and upload_prefix not in body and not extra:
        extra.append(f"[GitHub 发行页及附件]({github_url})")
    if extra:
        body += "\n\n" + " · ".join(extra)
    return body


def sync():
    if not os.environ.get("GITEE_TOKEN"):
        return "未配置 GITEE_TOKEN，跳过发行说明同步。"
    requested = os.environ.get("RELEASE_TAG", "").strip()
    where = "/tags/" + quote(requested, safe="") if requested else "/latest"
    source = api("github", where)
    tag = source["tag_name"]
    if requested and requested != tag:
        raise RuntimeError("GitHub 返回的标签与请求不符")
    if source.get("draft") is not False or source.get("prerelease") is not False or not source.get("published_at"):
        return "跳过草稿、预发布或尚未公开的版本。"

    path = "/tags/" + quote(tag, safe="")
    existing = api("gitee", path, missing_ok=True)
    if existing and existing["tag_name"] != tag:
        raise RuntimeError("Gitee 返回了其他标签，未修改")
    if existing and not requested:
        return "Gitee 已有此发行版，未指定 RELEASE_TAG 时保留原说明。"
    if existing and any(str(existing.get(k)).lower() in ("true", "1") for k in ("draft", "prerelease")):
        return "Gitee 上该标签是草稿或预发布版本，保持不变。"
    body = notes_for_gitee(source, existing or {})
    if body is None:
        return "找不到中文说明，保持 Gitee 发行版不变。"
    name = normalize(source.get("name")) or tag
    name = re.split(r"\s*[|｜/]\s*(?=English\b|Русский\b)", name, flags=re.I)[0].strip()
    if not CHINESE.search(name):
        name = f"{tag} 正式版"
    fields = {"tag_name": tag, "name": name, "body": body}
    if os.environ.get("DRY_RUN") == "true":
        if not existing:
            return "只读预览：Gitee 暂无该标签的发行版，对应中文说明可以新建。"
        same = existing.get("name") == name and normalize(existing.get("body")) == body
        return "只读预览：两站已读取，中文说明一致。" if same else "只读预览：两站已读取，中文说明有差异，未写入。"
    if existing:
        if existing.get("name") == name and normalize(existing.get("body")) == body:
            return "发行说明没有变化。"
        # Gitee V5 更新接口要求原标签名。只更新名称和说明，保持原目标和附件。
        api("gitee", f"/{int(existing['id'])}", method="PATCH", data=fields)
    else:
        api("gitee", "", method="POST", data={**fields, "target_commitish": "main"})

    saved = api("gitee", path)
    if (saved["tag_name"] != tag or saved.get("name") != name
            or normalize(saved.get("body")) != body
            or (existing and saved.get("id") != existing["id"])):
        raise RuntimeError("Gitee 发行说明回读不符，请检查发行版")
    return "Gitee 中文发行说明已同步，未操作附件。"


if __name__ == "__main__":
    try:
        print(sync())
    except RuntimeError as error:
        raise SystemExit(str(error)) from None
