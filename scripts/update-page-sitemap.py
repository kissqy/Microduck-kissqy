"""After update-sitemap.py, export a URL-only sitemap and verify static navigation."""
import argparse
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin, urlsplit
from xml.etree import ElementTree

DOCS = Path(__file__).resolve().parents[1] / "docs"
SITE = "https://kissqy.github.io/Microduck-kissqy/"


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.hrefs = set()

    def handle_starttag(self, tag, attrs):
        if tag == "a" and (href := dict(attrs).get("href")):
            self.hrefs.add(href)


def check_navigation(urls):
    if SITE not in urls or len(set(urls)) != len(urls):
        raise SystemExit("Missing home page or duplicate sitemap entries")
    remaining = set(urls)
    pending = [SITE]
    while pending:
        url = pending.pop()
        if url not in remaining:
            continue
        remaining.remove(url)
        path = DOCS / url.removeprefix(SITE)
        if url.endswith("/"):
            path /= "index.html"
        links = Links()
        links.feed(path.read_text(encoding="utf-8"))
        links.close()
        for href in links.hrefs:
            target = urlsplit(urljoin(url, href))._replace(query="", fragment="").geturl()
            if target.endswith("/index.html"):
                target = target.removesuffix("index.html")
            if target in remaining:
                pending.append(target)
    if remaining:
        raise SystemExit("Unreachable from homepage: " + ", ".join(sorted(remaining)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Check without writing")
    args = parser.parse_args()
    root = ElementTree.parse(DOCS / "sitemap.xml")
    ns = {"s": "http://www.sitemaps.org/schemas/sitemap/0.9"}
    urls = [node.text for node in root.findall("s:url/s:loc", ns)]
    if any(not url or not url.startswith(SITE) or ".." in url.split("/") for url in urls):
        raise SystemExit("Invalid page URL in sitemap.xml")
    check_navigation(urls)
    data = "".join(url + "\n" for url in urls).encode("utf-8")
    target = DOCS / "sitemap.txt"
    if args.check:
        if not target.exists() or target.read_bytes() != data:
            raise SystemExit("Run python3 scripts/update-page-sitemap.py to refresh sitemap.txt")
    else:
        target.write_bytes(data)
    print(f"Checked {len(urls)} reachable pages.")


if __name__ == "__main__":
    main()
