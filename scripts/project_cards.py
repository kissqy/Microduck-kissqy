"""Render the shared video cards, Feetech certificate and licensing notices on every content page."""
from html import escape
from os.path import relpath
from pathlib import Path
import json
import re

START = '<!-- project-cards:start -->'
END = '<!-- project-cards:end -->'
CERTIFICATE = 'assets/feetech-kissqy-certificate.webp'
STYLE_VERSION = '20261231-models'


def render_cards(english=False, russian=False, *, certificate=CERTIFICATE):
    language = ".en" if english else ""
    viewer = (Path(certificate).parent.parent / 'certificate.js').as_posix()
    if russian:
        path = Path(__file__).resolve().parents[1] / "docs/i18n/ru/common.json"
        words = json.loads(path.read_text(encoding="utf-8"))

    def label(zh, en, tag='span', cls=''):
        klass = f' class="{cls}"' if cls else ''
        text = escape(en if english else zh)
        if russian:
            text = escape(words[en.strip()])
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

    videos = video(
        'https://www.bilibili.com/video/BV1kuyjzjEC1/',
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

    return f'''{START}
<div class="project-cards">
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
  <aside class="project-notice model-notice" role="note" aria-labelledby="model-notice-title" data-model-notice>
    <div class="project-notice__heading">
      <svg class="project-notice__icon" viewBox="0 0 24 24" fill="none" aria-hidden="true" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"><path d="M12 2 4 5v6c0 5 3.3 8.4 8 11 4.7-2.6 8-6 8-11V5Z"/><path d="m8.5 11.5 2.4 2.4 4.8-5.1"/></svg>
      <h2 class="project-notice__title" id="model-notice-title">{label('自训练模型声明', 'Models trained by kissqy')}</h2>
    </div>
    <p>{label('欢迎个人非商业使用。分享模型时，请保留 kissqy 署名和原仓库链接。', 'Personal, noncommercial use is welcome. When sharing models, credit kissqy and link to the original repository.')} {label('自训练模型已完成权重指纹留档，可进行来源核验。', 'We keep weight fingerprints to verify the origin of models trained by kissqy.', 'strong')}</p>
    <div class="project-notice__footer">
      <a href="https://github.com/kissqy/Microduck-kissqy/blob/main/microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS{language}.md" target="_blank" rel="noopener noreferrer">{label('模型使用与授权说明', 'Model use and licensing')}</a>
      <a href="https://github.com/kissqy/Microduck-kissqy/blob/main/microduck-hd1910/docs/MODEL-PROVENANCE{language}.md" target="_blank" rel="noopener noreferrer">{label('模型来源清单', 'Model sources')}</a>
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
        css = Path(relpath(docs / 'project-notice.css', path.parent)).as_posix()
        before, count = re.subn(
            r'<link rel="stylesheet" href="(?:\.\./)*project-notice\.css(?:\?[^"]*)?">',
            f'<link rel="stylesheet" href="{css}?v={STYLE_VERSION}">', before,
        )
        if count != 1:
            raise ValueError(f'Expected one shared card stylesheet in {path}')
        href = Path(relpath(certificate, path.parent)).as_posix()
        cards = render_cards('<html lang="en">' in source, '<html lang="ru">' in source,
                             certificate=href)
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
