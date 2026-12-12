"""Regenerate docs/sitemap.xml from published HTML. Run with --check in validation."""
import argparse
import json
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin, urlsplit

DOCS = Path(__file__).resolve().parents[1] / "docs"
SITE = "https://kissqy.github.io/Microduck-kissqy/"


class Page(HTMLParser):
    def __init__(self, url):
        super().__init__()
        self.url = url
        self.canonical = None
        self.skip = False
        self.images = {}
        self.videos = []
        self.sources = set()
        self.structured = False

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "link" and attrs.get("rel") == "canonical":
            self.canonical = attrs["href"]
        if tag == "meta":
            if attrs.get("http-equiv", "").lower() == "refresh":
                self.skip = True
            if attrs.get("name", "").lower() in {"robots", "googlebot"}:
                if "noindex" in attrs.get("content", "").lower():
                    self.skip = True
        if tag == "img" and attrs.get("src"):
            src = urljoin(self.url, attrs["src"])
            path = urlsplit(src).path.lower()
            if src.startswith(SITE + "assets/") and not any(
                s in path for s in ("-thumb.", "wechat-qr", "purchase-qr", "/icons/")
            ):
                self.images[src] = None
        if tag == "video" and attrs.get("src"):
            self.sources.add(urljoin(self.url, attrs["src"]))
        if tag == "script":
            self.structured = attrs.get("type") == "application/ld+json"

    def handle_endtag(self, tag):
        if tag == "script":
            self.structured = False

    def handle_data(self, data):
        if not self.structured:
            return
        obj = json.loads(data)
        for node in obj if isinstance(obj, list) else obj.get("@graph", [obj]):
            # Only list a video on its dedicated watch page.
            video = node.get("mainEntity")
            if isinstance(video, dict) and video.get("@type") == "VideoObject":
                self.videos.append(video)

    def append_to(self, root):
        item = ET.SubElement(root, "url")
        ET.SubElement(item, "loc").text = self.url
        for image in self.images:
            ET.SubElement(ET.SubElement(item, "image:image"), "image:loc").text = image
        for video in self.videos:
            if video["contentUrl"] not in self.sources:
                raise ValueError(f"Missing matching video element on {self.url}")
            entry = ET.SubElement(item, "video:video")
            for field, key in (
                ("thumbnail_loc", "thumbnailUrl"),
                ("title", "name"),
                ("description", "description"),
                ("content_loc", "contentUrl"),
                ("publication_date", "uploadDate"),
            ):
                ET.SubElement(entry, "video:" + field).text = video[key]


def generate():
    root = ET.Element("urlset", {
        "xmlns": "http://www.sitemaps.org/schemas/sitemap/0.9",
        "xmlns:image": "http://www.google.com/schemas/sitemap-image/1.1",
        "xmlns:video": "http://www.google.com/schemas/sitemap-video/1.1",
    })
    pages = {}
    for path in DOCS.rglob("*.html"):
        if path.name == "404.html" or path.match("google*.html"):
            continue
        url = SITE + path.relative_to(DOCS).as_posix()
        if path.name == "index.html":
            url = url.removesuffix("index.html")
        page = Page(url)
        page.feed(path.read_text(encoding="utf-8"))
        page.close()
        if page.skip:
            continue
        if page.canonical != url:
            raise ValueError(f"Expected canonical {url}, got {page.canonical!r}")
        pages[url] = page
    if SITE not in pages:
        raise ValueError("Homepage missing")
    for url in sorted(pages):
        pages[url].append_to(root)
    ET.indent(root)
    return ET.tostring(root, encoding="utf-8", xml_declaration=True) + b"\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Exit nonzero if the sitemap is stale")
    args = parser.parse_args()
    data = generate()
    target = DOCS / "sitemap.xml"
    if args.check:
        if not target.exists() or target.read_bytes() != data:
            raise SystemExit("Run python3 scripts/update-sitemap.py to refresh docs/sitemap.xml")
    else:
        target.write_bytes(data)
