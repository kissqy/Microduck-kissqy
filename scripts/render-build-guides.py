#!/usr/bin/env python3
"""Render the build route from docs/build/data.json. No runtime dependencies.

Update prices in data.json, then run python3 scripts/render-build-guides.py.
The budget and shopping pages also read this same data in the browser.
"""
from pathlib import Path
from html import escape as E
from shopping_details_content import render_self_solder_fragment
from first_connection_content import sync_first_connection
from project_cards import END as CARDS_END, sync_cards
import json
import re

ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'docs/build'
sync_cards(ROOT)
D=json.loads((OUT/'data.json').read_text())
REPO='https://github.com/kissqy/Microduck-kissqy'
FILE=REPO+'/blob/main/'
RAW=REPO+'/raw/refs/heads/main/'
IMAGE=REPO+'/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz'
CONSOLE=REPO+'/releases/latest'
IMAGE_RELEASE=REPO+'/releases/tag/console-studio-v313'
CONSOLE_RELEASE=CONSOLE
PRINTS=D['printingEdition']['archiveUrl']
PRINT_GUIDE=D['printingEdition']['guideUrl']
MAKERWORLD=D['printingEdition']['makerWorldUrl']
PARTS_PURCHASE='https://e.tb.cn/h.jhmwoGCAcQbwZRt?tk=i4416azfdRS'
PARTS_PHOTOS = (
    ('microduck-3d-printed-parts.webp', '3D 打印件', '3D-printed parts', 'Microduck 头壳、脸板、机身和腿部等 3D 打印件平铺图'),
    ('microduck-hardware-kit.webp', '整机零件包', 'Hardware kit', 'Microduck 手柄、15 个舵机、主控与板卡、电池、轴承、线束和紧固件平铺图'),
)

def parts_overview():
    figures = []
    for filename, zh, en, alt in PARTS_PHOTOS:
        url = '../assets/' + filename
        figures.append(
            f'<figure class="parts-photo-figure"><a class="parts-photo-link" href="{url}" target="_blank" rel="noopener">'
            f'<img src="{url}" alt="{E(alt)}" width="2048" height="1792" loading="lazy" decoding="async"></a>'
            f'<figcaption data-en="{E(en)}">{E(zh)}</figcaption></figure>'
        )
    return (
        '<section class="panel" id="parts-overview" aria-labelledby="parts-overview-title">'
        '<div class="parts-overview-heading"><h2 id="parts-overview-title">整机零件一览</h2>'
        '<span class="small" data-en="Open either image for a full-size view">点图放大查看</span></div>'
        '<div class="parts-overview-row">' + ''.join(figures) + '</div></section>'
    )

ROUTES=[('shopping.html','采购清单','我要花多少钱、买什么？','直接查看明细、参考总价和购买链接，按清单备齐零件。'),('assembly.html','装配接线','我要怎么装？','跟着部位和步骤，装好结构与接线。'),('start.html','走起来','我要让鸭子走起来','使用现成模型，完成刷机、标定与行走。'),('advanced.html','进阶玩法','进阶玩法 · 可选','正常复刻无需训练；想自训新动作或学习训练流程时再进入。')]
money=lambda cents:'以商品页为准' if cents is None else '¥'+f'{cents/100:,.2f}'
BODY=sum(x['subtotalCents'] for x in D['items'])
BOARDS=sum(x['subtotalCents'] for x in D['boards'] if not x.get('diyRequired') and x.get('subtotalCents') is not None)
FIXED_BOARDS=sum(x['subtotalCents'] for x in D['boards'] if x.get('diyRequired') and x.get('subtotalCents') is not None)
BASE=BODY+BOARDS+FIXED_BOARDS
DIY_OWN_MIN=BODY+FIXED_BOARDS+D['diyMaterialsMinCents']
DIY_OWN_MAX=BODY+FIXED_BOARDS+D['diyMaterialsMaxCents']
DIY_MIN=DIY_OWN_MIN+D['diyToolsMinCents']
DIY_MAX=DIY_OWN_MAX+D['diyToolsMaxCents']
QUOTED_COUNT=sum(x.get('subtotalCents') is not None for x in D['items']+D['boards'])
REQUIRED_COUNT=len(D['items'])+len(D['boards'])+len(D['unpriced'])+1

def link(url,label,cls=''):
 return f'<a href="{E(url,quote=True)}"'+(f' class="{cls}"' if cls else '')+'>'+label+'</a>'

def actions(*buttons):return '<div class="actions">'+''.join(buttons)+'</div>'

def keep_section_links_local(path):
    # The page's <base target="_blank"> opens references separately. Chapter links stay here.
    fragment = r'#[^"]*'
    local_href = rf'\shref="(?:{re.escape(path.name)})?{fragment}"'
    local_anchor = rf'<a\b(?=[^>]*{local_href})(?![^>]*\starget=)'
    page = path.read_text()
    path.write_text(re.sub(local_anchor, '<a target="_self"', page))

def printing_panel(identifier,checklist=False):
 edition=D['printingEdition']
 def label(tag,zh,en):
  return f'<{tag} data-en="{E(en,quote=True)}">{E(zh)}</{tag}>'
 def button(href,zh,en,primary=False):
  cls='btn primary' if primary else 'btn'
  return f'<a class="{cls}" href="{E(href,quote=True)}" data-en="{E(en,quote=True)}">{E(zh)}</a>'
 check='<label class="printing-check"><input type="checkbox" data-prepared="printing"><span data-en="Complete print set ready">整套打印件已备齐</span></label>' if checklist else ''
 tiles=''.join('<article>'+label('h3',f['title'],f['titleEn'])+label('p',f['description'],f['descriptionEn'])+'</article>' for f in edition['features'])
 title=label('h2','鸭子全套打印件 · 全新优化缝合怪版','Complete optimized FrankenDuck print set')
 intro=label('p','12 月 25 日更新了摆盘和分件切片参数。整包包含 45 个 STL，推荐直接打开 11 盘 3MF 工程。','December 25 update: revised layouts and per-part settings. Open the 11-plate 3MF to keep these settings. The set also includes 45 STLs.')
 buttons=actions(button(PRINTS,'下载完整打印包','Download the complete RAR',True),button(MAKERWORLD,'MakerWorld 打印配置','MakerWorld print profile'),button(PRINT_GUIDE,'11 盘选件与打印预览','Parts and previews for all 11 plates'),button(edition['url'],'联系作者代打','Printing service'))
 return f'<section class="panel printing-edition" id="{identifier}"><div class="edition-head"><div>{title}</div></div>{check}{intro}<div class="printing-features">{tiles}</div>{buttons}</section>'

def next_page(index):
 if index>=2:return '<section class="page-next"><div><small>完成第一次行走后</small><strong>继续熟悉日常操作</strong><p>摄像头、声音、手柄动作与关机，在中控教程里继续看。正常复刻无需训练。</p></div>'+link('start.html#buttons','打开中控使用教程 →','btn primary')+'</section>'
 f,_,title,desc=ROUTES[index+1]
 return '<section class="page-next"><div><small>下一步 · '+str(index+2).zfill(2)+'</small><strong>'+title+'</strong><p>'+desc+'</p></div>'+link(f,'继续下一步 →','btn primary')+'</section>'


CONSOLE_RELEASE_NOTE=f'<aside class="console-release-note" role="note"><strong>V340 中控 · 手机操控、共享 AI、蓝牙查 IP</strong><p>手机浏览器可直接操控鸭鸭、看视频，与电脑共用 Zero 上的 AI。鸭鸭联网后，手机或电脑的蓝牙设备列表会显示 <code>kissqy 当前IP</code>。已有 R3 在中控「系统维护」升级即可。</p><a href="{CONSOLE}">下载 V340 中控 ↓</a> · <a href="{CONSOLE_RELEASE}">V340 更新与手机连接教程 ↗</a></aside>'

def shell(filename,title,description,content,index=-1):
 # Keep published metadata, release notices and navigation when rebuilding prices.
 existing=OUT/filename
 if existing.exists():
  published=existing.read_text()
  if CARDS_END in published and '<footer class="site-footer">' in published:
   prefix=published.split(CARDS_END,1)[0]+CARDS_END
   footer='<footer class="site-footer">'+published.split('<footer class="site-footer">',1)[1]
   old_content=published.split(CARDS_END,1)[1].split('<footer class="site-footer">',1)[0]
   if filename != 'shopping.html':
    content=old_content
   else:
    heading=re.search(r'<section class="page-head">.*?</section>',old_content,re.S)
    if heading:content=re.sub(r'<section class="page-head">.*?</section>',lambda _:heading.group(),content,count=1,flags=re.S)
   solder=re.search(r'<!-- site-self-solder:start -->.*?<!-- site-self-solder:end -->',old_content,re.S)
   if filename=='shopping.html' and solder:
    content=content.replace('<section class="page-next">',solder.group()+'<section class="page-next">',1)
   page=prefix+content+footer
   if filename=='shopping.html':
    page=re.sub(r'build\.(js|css)\?v=[\w-]+',r'build.\1?v=20261213-boards',page)
    return page
   return re.sub(r'(build.js|power-reference.js)\?v=[\w-]+',r'\1?v=20261130-shopping-links',page)
 raise RuntimeError('Canonical build page missing: '+filename)

def head(number,title,lead,badge=''):
 return '<section class="page-head"><p class="eyebrow">'+number+'</p><div class="head-line"><div><h1>'+title+'</h1><p class="lead">'+lead+'</p></div>'+(f'<span class="badge">{badge}</span>' if badge else '')+'</div></section>'

cards=''.join(f'<a class="route-card" href="{f}"><b>{i+1:02}'+(' · 可选' if i==3 else '')+f'</b><h2>{title}</h2><p>{desc}</p><span>'+('了解进阶玩法 →' if i==3 else '进入这一步 →')+'</span></a>' for i,(f,_,title,desc) in enumerate(ROUTES))
overview=head('MICRODUCK · kissqy / BUILD','三步，让鸭子走起来。','① 预算与采购 → ② 装配与接线 → ③ 刷机、标定与行走。项目提供系统镜像、中文机器人中控与现成动作模型；第④项为可选进阶。','正常复刻无需训练')+f'<div class="route-grid">{cards}</div>'
overview+='''<section class="panel"><h2>已经做了一部分？从当前进度继续</h2><div class="pill-row"><a href="shopping.html">准备采购</a><a href="assembly.html">零件已买齐</a><a href="start.html#flash">结构已经装好</a><a href="start.html#network">已刷好镜像</a><a href="start.html#calibration">已连接中控</a></div></section><a href="../one-leg-balance.html"><img class="feature-photo" src="../assets/community-one-leg-banner.webp?v=20261122-group4" alt="Microduck 实机与单脚独立成果，点击观看视频" width="1586" height="992"></a><section class="panel"><h2>这条路线会用到什么</h2><div class="complete-grid"><div><strong>完整制作资料</strong><p>采购链接、打印文件、板卡说明和装配参考。</p></div><div><strong>中文机器人中控</strong><p>连接、标定、观察反馈、操作与维护。</p></div><div><strong>配套现成模型</strong><p>先体验行走和已有动作，再探索更多玩法。</p></div></div></section>'''

# Keep old budget URLs useful without another selection page.

def group_price(group_id):
 return money(sum(item['subtotalCents'] for item in D['items']+D['boards'] if item['group']==group_id and item.get('subtotalCents') is not None))

def highlight_spec(value,item):
 text=E(value)
 for phrase in item.get('highlights',[]):
  escaped=E(phrase)
  text=text.replace(escaped,'<strong class="board-feature">'+escaped+'</strong>')
 return text

def purchase_translation(item,key,label):
 translation=item.get(key+'En')
 if not translation:
  return label
 if item[key] in item.get('highlights',[]):
  return f'<strong class="board-feature" data-en="{E(translation,quote=True)}">{E(item[key])}</strong>'
 return f'<span data-en="{E(translation,quote=True)}">{label}</span>'

def purchase_row(item,optional=False):
 descriptions=[purchase_translation(item,key,highlight_spec(item[key],item)) for key in ('spec','note') if item.get(key)]
 details='<span class="spec">'+'<br>'.join(descriptions)+'</span>' if descriptions else ''
 name='<strong>'+purchase_translation(item,'name',E(item['name']))+'</strong>'
 if optional and not item.get('includeWhenChecked'):
  badge='滑轮选配' if item['id']=='rollers' else '<span data-en="Optional">选配</span>'
  body=name+' <span class="badge">'+badge+'</span>'+details
 else:
  body=f'<label class="prepared-label"><input type="checkbox" data-prepared="{item["id"]}" aria-label="{E(item["name"],quote=True)} 已备齐"><span>'+name+details+'</span></label>'
 reference=item.get('reference')
 if reference:
  label=purchase_translation(reference,'label',E(reference['label']))
  body+=link(reference['url'],label,'spec')
 unit=purchase_translation(item,'unit',E(item['unit']))
 buy_label='<span data-en="Buy ↗">购买 ↗</span>'
 choice=item.get('purchaseAlternative')
 amount=money(item['subtotalCents'])
 if item['subtotalCents'] is None:
  amount=f'<span data-en="See listing">{amount}</span>'
 if choice:
  buy_label=f'<span data-en="{E(choice["standaloneEn"],quote=True)}">{E(choice["standaloneZh"])}</span>'
  body+=f'<div class="spec purchase-alternative" data-en="{E(choice["en"],quote=True)}">{E(choice["zh"])}</div>'
  status=E(choice.get('replacedZh','已包含'))
  status_en=E(choice.get('replacedEn','Included'),quote=True)
  amount=f'<span class="standalone-price">{amount}</span><span class="included-price" data-en="{status_en}">{status}</span>'
 row_id='optional' if optional and item['id']=='rollers' else item.get('anchorId')
 anchor=f' id="{E(row_id,quote=True)}"' if row_id else ''
 if item['group']=='boards':anchor+=f' data-board-id="{item["id"]}"'
 purchase=link(item['url'],buy_label)
 if item.get('detailsUrl'):
  purchase+=' · '+link(item['detailsUrl'],'装配图解')
 if item.get('guideUrl'):
  purchase+=' · '+link(item['guideUrl'],'板卡专题')
 if item.get('projectUrl'):
  purchase+=' · '+link(item['projectUrl'],'<span data-en="EDA project">EDA 工程</span>')
 return f'<tr{anchor}><td class="item-name">{body}</td><td class="quantity" data-label="参考采购量">{item["quantity"]} {unit}</td><td class="amount" data-label="小计">{amount}</td><td class="buy">'+purchase+'</td></tr>'

def purchase_table(rows):
 return ('<div class="table-wrap"><table class="shopping-table"><thead><tr>'
         '<th>物品与指定规格</th><th>参考采购量</th><th class="amount">小计</th><th>购买入口</th>'
         '</tr></thead><tbody>'+''.join(rows)+'</tbody></table></div>')

shop=head('01 / SHOPPING DETAILS','我要买什么？','下面就是成品板路线的采购清单：按型号、数量和购买入口准备。','完整参考配置 · 含备料')
shop+=f'<div class="summary-bar"><div><small><span data-priced-count>{QUOTED_COUNT}</span> 项已列价采购参考</small><strong data-base-total>{money(BASE)}</strong><small>默认含 HUB ¥69 和普通香蕉板 ¥39，换自锁开关款加 ¥40，打印费用另计</small></div>'
shop+='<div class="shopping-actions">'+link('#boards','查看采购明细 ↓','btn')+'<button class="btn" id="print-list" type="button" data-en="Print checklist">打印这份清单</button></div></div>'
shop+=f'<div class="check-status"><div class="shopping-progress"><span id="prepared-count">0 / {REQUIRED_COUNT} 项已备齐</span><span><span data-en="Remaining priced items">未勾选的已列价项目合计</span> <strong id="remaining-total">{money(BASE)}</strong></span></div><button id="reset-prepared" type="button">重置勾选</button></div><div class="progress" aria-hidden="true"><span id="prepared-bar"></span></div>'
shop+='<p class="price-note" data-en="Check off parts you already have. Progress is saved on this device only. One servo cable kit includes all three lengths. Other quantities include spares.">勾选已买到或可复用的物品，进度只保存在这台设备。舵机线只需买 1 包，三种长度都已包含。其他物料的参考采购量含备料。</p>'
shop+='<nav class="toc" aria-label="采购分类">'+''.join(link('#'+g['id'],purchase_translation(g,'name',E(g['name']))) for g in D['groups'])+link('#printing-kit','打印件与代打')+link('#parts-overview','零件一览')+'</nav>'
for group in D['groups']:
 optional_items=[item for item in D['optional'] if item.get('group')==group['id']]
 subtotal=group_price(group['id'])
 if any(item.get('includeWhenChecked') for item in optional_items) or any(item.get('purchaseAlternative') and item['group']==group['id'] for item in D['boards']+D['items']):
  subtotal=f'<span data-group-total="{group["id"]}">{subtotal}</span>'
 subtotal_note='（必选小计，选配另计）' if any(not item.get('includeWhenChecked') for item in optional_items) else ''
 shop+=f'<section class="purchase-group" id="{group["id"]}">'
 title=purchase_translation(group,'name',E(group['name']))
 heading=f'<h2>{title} <span class="small">{subtotal}{subtotal_note}</span>'
 if group['id']=='boards':
  heading+=link('#self-solder','手工焊','self-solder-link')+'</h2>'
  shop+='<div class="board-purchase-heading">'+heading+link(PARTS_PURCHASE,'整机零件购买 ↗','btn primary')+'</div>'
 else:shop+=heading+'</h2>'
 # Display each upgrade immediately after the part it replaces.
 extras={item['id']:item for item in optional_items}
 rows=[]
 for item in D['boards']+D['items']:
  if item['group']!=group['id']:continue
  rows.append(purchase_row(item))
  alternative=extras.pop(item.get('purchaseAlternative',{}).get('itemId'),None)
  if alternative:rows.append(purchase_row(alternative,True))
 rows.extend(purchase_row(item,True) for item in extras.values())
 shop+=purchase_table(rows)+'</section>'
shop+=printing_panel('printing-kit',True)

shop+=parts_overview()+next_page(0)
(OUT/'shopping.html').write_text(shell('shopping.html','我要买什么','Microduck 成品板路线的完整参考采购清单：型号、数量、价格、购买链接和待补项目。',shop,0))
shopping_path=OUT/'shopping.html'
shopping_page=shopping_path.read_text()
import re
shopping_page=re.sub(r'<!-- site-self-solder:start -->.*?<!-- site-self-solder:end -->',lambda _:render_self_solder_fragment(ROOT,D),shopping_page,flags=re.S)
shopping_path.write_text(shopping_page)

# The 3D viewer, wiring reference and photo guide are independent static pages.
# The part-specific photo markers remain in assembly.html for body_assembly_content.py.
# shell() keeps the published first-walk guide. Do not duplicate its network
# settings or download credentials in the shopping-page generator.
(OUT/'start.html').write_text(shell('start.html','我要让鸭子走起来','','',2))

advanced=head('04 / OPTIONAL','进阶玩法：训练自己的动作。','正常复刻无需训练，直接使用配套现成模型即可。只有想自己训练新动作，或想学习强化学习训练流程时，再进入这里。','可选 · 不影响正常复刻')
advanced+='<section class="note-box"><p><strong>只是想装好、让鸭子走起来？完成前三步就够了。</strong>刷入配套镜像、完成本机标定后，即可使用已提供的动作模型。</p>'+actions(link('start.html','回到第三步：让鸭子走起来 →','btn primary'))+'</section>'
advanced+='<section class="panel"><h2>想训练新动作，或了解模型怎么来的</h2><p>使用独立训练中控，选择任务与配方、观察奖励与训练日志、在仿真中评估，再导出模型进行实机验证。训练和日常操控使用不同中控；普通使用打开机器人中控即可。</p>'+actions(link(FILE+'microduck-hd1910/training-console/README.zh-CN.md','阅读训练中控指南','btn primary'),link('../training/','在线体验训练界面','btn'),link(RAW+'versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip','下载训练中控 R1.5.27','btn'))+'<p class="small">在线演示使用模拟数据，不会真正启动训练。实际训练需要 NVIDIA GPU 和 Linux／WSL2，环境准备与操作按训练指南完成。</p></section>'
advanced+='<section class="panel"><h2>从一个任务开始</h2><ol><li>按指南准备训练环境，选择想探索的动作与配方。</li><li>设置训练参数，加入队列并开始；通过曲线和日志观察训练进展。</li><li>保存检查点，在仿真里评估，通过后再导出模型包。</li><li>核对模型部署要求和本机标定，再进行实机验证。</li></ol><p>仿真通过不等于真机已经通过。自己的训练成果、上游代码和教师模型分别遵循对应许可。</p>'+actions(link(FILE+'microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.md','软件与自训模型许可','btn'),link(FILE+'microduck-hd1910/docs/MODEL-PROVENANCE.md','查看已发布模型来源','btn'))+'</section>'
(OUT/'advanced.html').write_text(shell('advanced.html','进阶玩法 · 训练可选','正常复刻无需训练。仅当想自训新动作或学习训练流程时，使用独立训练中控探索进阶玩法。',advanced,3))

sync_first_connection(ROOT)
for filename in [*(route[0] for route in ROUTES), 'model.html', 'wiring.html']:
    keep_section_links_local(OUT / filename)
print('Updated build guides; homepage and retired routes remain unchanged.')



