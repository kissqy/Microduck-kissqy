"""Render the self-soldering checklist from the maintained hardware and tool lists."""
from html import escape
from pathlib import Path
import re


def inline(text):
    tokens = []
    def keep(value):
        tokens.append(value)
        return f'@@TOKEN{len(tokens)-1}@@'
    text = re.sub(r'\[([^\]]+)\]\(([^)]+)\)',
                  lambda m: keep(f'<a href="{escape(m[2], quote=True)}">{escape(m[1])}</a>'), text)
    text = re.sub(r'<br\s*/?>', lambda _: keep('<br>'), text, flags=re.I)
    text = escape(text).replace(r'\*', '*').replace(r'\|', '|')
    text = re.sub(r'\*\*(.+?)\*\*', r'<strong>\1</strong>', text)
    text = re.sub(r'`([^`]+)`', r'<code>\1</code>', text)
    for i, value in enumerate(tokens):
        text = text.replace(f'@@TOKEN{i}@@', value)
    return text


def tables(markdown):
    """Convert source table rows without changing their labels, quantities or links."""
    lines = markdown.splitlines()
    result = []
    i = 0
    while i < len(lines):
        line = lines[i].strip()
        if line.startswith('##### '):
            result.append('<h3>' + inline(line[6:]) + '</h3>')
        if line.startswith('|'):
            rows = []
            while i < len(lines) and lines[i].lstrip().startswith('|'):
                cells = re.split(r'(?<!\\)\|', lines[i].strip().strip('|'))
                if not all(re.fullmatch(r'\s*:?-+:?\s*', c) for c in cells):
                    rows.append([inline(c.strip()) for c in cells])
                i += 1
            if rows:
                header = ''.join('<th>' + c + '</th>' for c in rows[0])
                body = ''.join('<tr>' + ''.join('<td>' + c + '</td>' for c in row) + '</tr>' for row in rows[1:])
                result.append('<div class="table-wrap"><table class="shopping-table"><thead><tr>' + header + '</tr></thead><tbody>' + body + '</tbody></table></div>')
            continue
        i += 1
    return ''.join(result)


def render_self_solder(root, data):
    root = Path(root)
    hardware = (root / 'hardware/README.md').read_text()
    tools = (root / 'docs/BUILD-TOOLS.md').read_text()
    source = (root / 'docs/build/shopping.html').read_text()
    money = lambda cents: '¥' + f'{cents / 100:,.2f}'
    span = lambda low, high: money(low) + '–' + money(high)
    body = sum(x['subtotalCents'] for x in data['items'])
    fixed = sum(x['subtotalCents'] for x in data['boards'] if x.get('diyRequired'))
    minimum = body + fixed + data['diyMaterialsMinCents'] + data['diyToolsMinCents']
    maximum = body + fixed + data['diyMaterialsMaxCents'] + data['diyToolsMaxCents']
    parts = hardware.split('#### HAT 与 IMU 板上器件', 1)[1].split('#### 裸板与打样', 1)[0]
    pcbs = hardware.split('#### 裸板与打样', 1)[1].split('### 完整位号BOM', 1)[0]
    tool_rows = tools.split('| 商品 / 用品 |', 1)[1]
    tool_rows = '| 商品 / 用品 |' + tool_rows.split('\n\n价格为原订单', 1)[0]
    repo = 'https://github.com/kissqy/Microduck-kissqy/blob/main/'
    content = f'''<section class="page-head"><p class="eyebrow">01 / SELF SOLDERING</p><div class="head-line"><div><h1>手工自焊 HAT／IMU，要买什么？</h1><p class="lead">PCB、元件和工具按下面的明细准备。这里统一按从零购买工具计算。</p></div><span class="badge">含焊接与烧录工具</span></div></section>
<div class="summary-bar"><div><small>整机参考合计 · 自焊 HAT／IMU＋从零购买工具</small><strong>{span(minimum, maximum)}</strong><small>打印费用、额外线束与运费另计</small></div><a class="btn" href="shopping.html#boards">返回成品板采购清单 →</a></div>
<section class="panel"><h2>这份明细怎么计算</h2><p>用自焊 PCB 与元件替换成品 HAT／IMU；HUB 和香蕉取电板继续按成品购买。其余机器人零件见<a href="shopping.html#electronics">通用零件清单</a>。</p><div class="table-wrap"><table class="shopping-table"><thead><tr><th>项目</th><th>参考金额</th></tr></thead><tbody><tr><td>机器人本体与通用零件</td><td>{money(body)}</td></tr><tr><td>HUB＋香蕉取电板</td><td>{money(fixed)}</td></tr><tr><td>HAT＋IMU 首批 PCB 与元件</td><td>{span(data['diyMaterialsMinCents'], data['diyMaterialsMaxCents'])}</td></tr><tr><td>焊接、烧录工具与耗材</td><td>{span(data['diyToolsMinCents'], data['diyToolsMaxCents'])}</td></tr><tr><td><strong>参考合计</strong></td><td><strong>{span(minimum, maximum)}</strong></td></tr></tbody></table></div><p class="small">材料金额沿用历史采购记录，当前 AMP2.0 接口等更新器件需按现行 BOM 核价；实际价格以下单时为准。</p></section>
<nav class="toc" aria-label="自焊采购分类"><a href="#pcbs">PCB 与工程</a><a href="#materials">板上元件</a><a href="#tools">工具与耗材</a><a href="#finish">烧录与装配</a></nav>
<section class="purchase-group" id="pcbs"><h2>01 · HAT、IMU PCB 与工程</h2><p>使用仓库当前 AMP2.0 版本，按对应工程生成生产文件。</p><div class="actions"><a class="btn primary" href="{repo}hardware/ProPrj_HAT_REVA_SCH_2026-10-15.epro2">HAT 工程 ↗</a><a class="btn" href="{repo}hardware/README.md#采购清单">工程与完整位号 BOM ↗</a></div>{tables(pcbs)}</section>
<section class="purchase-group" id="materials"><h2>02 · HAT、IMU 板上元件明细</h2><p class="small">两板共用元件合并采购，按 HAT／IMU 各自位号核对用量。包装数量与单板用量分别列出。</p>{tables(parts)}</section>
<section class="purchase-group" id="tools"><h2>03 · 焊接、烧录工具与耗材</h2><p>按从零配齐工具列出，参考预留 {span(data['diyToolsMinCents'], data['diyToolsMaxCents'])}。锡膏包装择一；钢网按 HAT、IMU 两张准备。</p>{tables(tool_rows)}</section>
<section class="panel" id="finish"><h2>备齐后：焊接、IMU 烧录与装配</h2><p>完成焊接后，按配套指南烧录自焊 IMU，再核对接线与电源。</p><div class="actions"><a class="btn primary" href="{repo}hardware/IMU-FIRMWARE.md">IMU 烧录指南 ↗</a><a class="btn" href="assembly.html">进入装配接线 →</a><a class="btn" href="shopping.html">返回整机采购清单</a></div></section>'''
    prefix = source.split('<section class="page-head">', 1)[0]
    footer = '<footer class="site-footer">' + source.split('<footer class="site-footer">', 1)[1]
    footer = re.sub(r'<script\b[^>]*>.*?</script>', '', footer, flags=re.S)
    page = prefix + content + footer
    page = page.replace('https://kissqy.github.io/Microduck-kissqy/build/shopping.html', 'https://kissqy.github.io/Microduck-kissqy/build/self-solder.html')
    page = page.replace('Microduck 飞特 HD1910 采购清单：舵机、HAT、IMU、HUB 与零件 | kissqy', 'Microduck HAT、IMU 手工自焊明细：PCB、元件与工具 | kissqy')
    page = page.replace('Microduck 机器人鸭复刻材料清单：飞特 HD1910 舵机、Radxa ZERO 3W、HAT／IMU／HUB、IMX219、ToF、线材、电池和螺丝，含规格、数量、装配实拍与购买入口。', 'Microduck HAT、IMU 手工自焊采购明细：当前 AMP2.0 PCB、元件用量、购买入口与焊接烧录工具，统一按从零购买工具计算。')
    page = page.replace('<main class="wrap">', '<main class="wrap self-solder-page">', 1)
    (root / 'docs/build/self-solder.html').write_text(page)


def legacy_budget_page():
    return '''<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>采购清单 · Microduck kissqy</title><link rel="canonical" href="https://kissqy.github.io/Microduck-kissqy/build/shopping.html"></head><body><p>采购入口已合并到<a href="shopping.html">整机采购清单</a>。<a href="self-solder.html">手工自焊明细</a></p><script>const target=new URLSearchParams(location.search).get('boards')==='diy'?'self-solder.html':'shopping.html';location.replace(target);</script></body></html>'''
