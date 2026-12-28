"""Render the video, Feetech certificate and licensing cards, including the no-JS guides."""
from html import escape
from os.path import relpath
from pathlib import Path
import json
import re

START = '<!-- project-cards:start -->'
END = '<!-- project-cards:end -->'
CERTIFICATE = 'assets/feetech-kissqy-certificate.webp'


def render_cards(english=False, russian=False, *, certificate=CERTIFICATE, home=False):
    viewer = (Path(certificate).parent.parent / 'certificate.js').as_posix()
    if russian:
        path = Path(__file__).resolve().parents[1] / "docs/i18n/ru/common.json"
        words = json.loads(path.read_text(encoding="utf-8"))
        if home:
            words.update(json.loads(path.with_name("home.json").read_text(encoding="utf-8")))

    def label(zh, en, tag='span', cls=''):
        klass = f' class="{cls}"' if cls else ''
        text = escape(en if english else zh)
        if russian:
            text = escape(words[en.strip()])
            if en.endswith(' '):
                text += ' '
        translation = '' if english or russian else f' data-en="{escape(en)}"'
        return f'<{tag}{klass}{translation}>{text}</{tag}>'

    def video(url, title, description, extra_class=''):
        return f'''  <a class="duck-king-video{extra_class}" href="{url}" target="_blank" rel="noopener noreferrer">
    <div class="video-copy card-copy">
      <small><svg aria-hidden="true" viewBox="0 0 16 16" fill="currentColor"><path d="M3 1.5 14 8 3 14.5Z"/></svg>{label('BILIBILI · 作者亲授','BILIBILI · BY KISSQY')}</small>
      {label(*title, tag='strong')}
      {label(*description, tag='p')}
    </div>
    {label('观看视频 ↗','Watch ↗','span','duck-king-video-status card-action')}
  </a>'''

    intro = 'https://www.bilibili.com/video/BV1kuyjzjEC1/'
    if home:
        videos = video(
            intro,
            ('首次使用仓库？从这里开始', 'New to this repository? Start here'),
            ('从选购零件到刷机标定，先了解复刻鸭鸭的完整流程。', 'See the full build, from choosing parts to flashing and calibration.'),
        ) + '\n' + video(
            'https://www.bilibili.com/video/BV1TY2wzHEgy/',
            ('安装与标定详细解说', 'Assembly and calibration in detail'),
            ('跟着实机演示，一步步装好鸭鸭并标定舵机。', 'Follow along as kissqy assembles the robot and calibrates the servos.'),
            ' assembly-video',
        )
        notice = (
            label('非本仓库方案的硬件，不保证与本项目兼容。', 'Compatibility with hardware outside this repository’s designs is not guaranteed.', 'strong')
            + ' ' + label('本仓库未授权任何商业组织。', 'No commercial organization has been authorized.')
        )
    else:
        videos = video(
            intro,
            ('鸭王亲手教你做鸭 · 视频教程', 'Build a Microduck with kissqy'),
            ('跟着 kissqy，从采购、装配到刷机标定与进阶，手把手做出自己的 Microduck。', 'Follow the build from parts and assembly through flashing and calibration.'),
        )
        notice = (
            label('仅适配本仓库开源版本的 ', 'This guide supports only this repository’s open-source ')
            + label('HAT、IMU、HUB', 'HAT, IMU and HUB', 'strong')
            + label('。本仓库未授权任何商业组织。', ' boards. No commercial organization has been authorized.')
        )

    return f'''{START}
<div class="project-cards{' project-cards--home' if home else ''}">
{videos}
  <button type="button" class="feetech-certificate" commandfor="feetech-proof" command="show-modal" aria-haspopup="dialog">
    <span class="card-copy">
      <small><svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="9" r="7.5"/><path d="m8.5 9 2.5 2.5 4.5-5M7 15l-1.5 7 6.5-3 6.5 3-1.5-7"/></svg>FEETECH · kissqy</small>
      {label('飞特官方特约合作博主','Official Feetech guest blogger','strong')}
      {label('分享 HD1910 舵机在双足机器人上的安装、标定与调试经验。','How kissqy installs, calibrates and tests HD1910 servos on bipedal robots.','span','card-description')}
    </span>
    {label('查看证明','View certificate','span','card-action')}
  </button>
  <aside class="project-notice" role="note" aria-labelledby="project-notice-title" data-project-notice>
    <div class="project-notice__heading">
      <svg class="project-notice__icon" viewBox="0 0 24 24" fill="none" aria-hidden="true" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"><path d="M12 3 2 21h20L12 3Z"/><path d="M12 9v5m0 3v.1"/></svg>
      <h2 class="project-notice__title" id="project-notice-title">{label('硬件与授权','Hardware and licensing')}</h2>
    </div>
    <p>{notice}</p>
    <div class="project-notice__footer">
      <a href="https://github.com/kissqy/Microduck-kissqy/blob/main/docs/assets/purchase-wechat-qr.jpg" target="_blank" rel="noopener noreferrer">{label('商业授权请联系作者','Contact the author')}</a>
      <a href="https://github.com/kissqy/Microduck-kissqy/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">{label('查看分项许可','View licenses')}</a>
    </div>
  </aside>
</div>
<dialog id="feetech-proof" aria-labelledby="feetech-proof-title" closedby="any">
  <form method="dialog">
    <strong id="feetech-proof-title">{label('飞特特约合作博主证明','Feetech partnership certificate')}</strong>
    <button type="button" class="proof-zoom" aria-pressed="false" hidden>{label('原图','Actual size')}</button>
    <button type="submit" autofocus>{label('关闭','Close')} <span aria-hidden="true">×</span></button>
  </form>
  <div class="proof-sheet">
    <img srcset="{escape(certificate)} 704w" sizes="(max-width: 728px) 96vw, 704px" loading="lazy" width="704" height="1020" alt="FEETECH · kissqy · HD1910">
  </div>
</dialog>
<script defer src="{escape(viewer)}?v=20261224-dialog"></script>
{END}'''


def sync_cards(root, check=False):
    pages = 0
    docs = Path(root) / 'docs'
    certificate = docs / CERTIFICATE
    if not certificate.is_file():
        raise FileNotFoundError(certificate)
    for path in sorted(docs.rglob('*.html')):
        source = path.read_text(encoding='utf-8')
        if '<main ' not in source or 'id="main-content"' not in source:
            continue
        if source.count(START) != 1 or source.count(END) != 1:
            raise ValueError(f'Expected a single card group in {path}')
        before, rest = source.split(START)
        _, after = rest.split(END)
        if not re.search(r'<main [^>]*>\s*$', before):
            raise ValueError(f'Cards must come first in {path}')
        href = Path(relpath(certificate, path.parent)).as_posix()
        cards = render_cards('<html lang="en">' in source, '<html lang="ru">' in source,
                             certificate=href, home=path == docs / 'index.html')
        updated = before + cards + after
        if updated != source:
            if check:
                raise ValueError(f'Stale cards in {path}')
            path.write_text(updated, encoding='utf-8')
        pages += 1
    return pages


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    count = sync_cards(Path(__file__).resolve().parents[1], parser.parse_args().check)
    print(f'Checked shared cards on {count} pages.')
