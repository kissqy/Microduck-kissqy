#!/usr/bin/env python3
"""Render the build route from docs/build/data.json. No runtime dependencies.

Update prices in data.json, then run python3 scripts/render-build-guides.py.
The budget and shopping pages also read this same data in the browser.
"""
from pathlib import Path
from html import escape as E
from head_assembly_content import render_gallery, render_face_m4_gallery, render_hat_wiring
from body_assembly_content import render_photo_group
from shopping_details_content import render_self_solder_fragment
from first_connection_content import sync_first_connection
import json
import re

ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'docs/build'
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
        '<span class="small" data-en="Open either image for a full-size view">点击图片查看原图</span></div>'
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
    local_href = rf'\shref="(?:{fragment}|{re.escape(path.name)}(?:{fragment})?)"'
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
 intro=label('p','46 个 STL 和 1 个 11 盘 3MF，按鸭脸、开关和脚型选件。','46 STLs and one 11-plate 3MF. Pick the parts for your face board, switch and feet.')
 buttons=actions(button(PRINTS,'下载完整打印包','Download the complete RAR',True),button(MAKERWORLD,'MakerWorld 打印配置','MakerWorld print profile'),button(PRINT_GUIDE,'11 盘选件与打印预览','Parts and previews for all 11 plates'),button(edition['url'],'联系作者代打','Printing service'))
 return f'<section class="panel printing-edition" id="{identifier}"><div class="edition-head"><div>{title}</div></div>{check}{intro}<div class="printing-features">{tiles}</div>{buttons}</section>'

def next_page(index):
 if index>=2:return '<section class="page-next"><div><small>完成第一次行走后</small><strong>继续熟悉日常操作</strong><p>摄像头、声音、手柄动作与关机，在中控教程里继续看。正常复刻无需训练。</p></div>'+link('start.html#buttons','打开中控使用教程 →','btn primary')+'</section>'
 f,_,title,desc=ROUTES[index+1]
 return '<section class="page-next"><div><small>下一步 · '+str(index+2).zfill(2)+'</small><strong>'+title+'</strong><p>'+desc+'</p></div>'+link(f,'继续下一步 →','btn primary')+'</section>'

PROJECT_NOTICE = "<aside class=\"project-notice\" role=\"note\" aria-labelledby=\"project-notice-title\" data-project-notice>\n<div class=\"project-notice__heading\"><svg class=\"project-notice__icon\" viewBox=\"0 0 24 24\" fill=\"none\" aria-hidden=\"true\"><path d=\"M12 3 2 21h20L12 3Z\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linejoin=\"round\"/><path d=\"M12 9v5m0 3v.1\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"/></svg><h2 class=\"project-notice__title\" id=\"project-notice-title\">硬件与授权</h2></div>\n<p>仅适配本仓库开源版本的 <strong>HAT、IMU、HUB</strong>。本仓库未授权任何商业组织。</p>\n<div class=\"project-notice__footer\"><a href=\"https://github.com/kissqy/Microduck-kissqy/blob/main/docs/assets/purchase-wechat-qr.jpg\">商业授权请联系作者</a><a href=\"https://github.com/kissqy/Microduck-kissqy/blob/main/LICENSE\">查看分项许可</a></div>\n</aside>"

CONSOLE_RELEASE_NOTE=f'<aside class="console-release-note" role="note"><strong>V340 中控 · 手机操控、共享 AI、蓝牙查 IP</strong><p>手机浏览器可直接操控鸭鸭、看视频，与电脑共用 Zero 上的 AI。鸭鸭联网后，手机或电脑的蓝牙设备列表会显示 <code>kissqy 当前IP</code>。已有 R3 在中控「系统维护」升级即可。</p><a href="{CONSOLE}">下载 V340 中控 ↓</a> · <a href="{CONSOLE_RELEASE}">V340 更新与手机连接教程 ↗</a></aside>'

def shell(filename,title,description,content,index=-1):
 # Keep published metadata, release notices and navigation when rebuilding prices.
 existing=OUT/filename
 if existing.exists():
  published=existing.read_text()
  if PROJECT_NOTICE in published and '<footer class="site-footer">' in published:
   prefix=published.split(PROJECT_NOTICE,1)[0]+PROJECT_NOTICE
   footer='<footer class="site-footer">'+published.split('<footer class="site-footer">',1)[1]
   old_content=published.split(PROJECT_NOTICE,1)[1].split('<footer class="site-footer">',1)[0]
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
    page=re.sub(r'build\.(js|css)\?v=[\w-]+',r'build.\1?v=20261213-tof-r2',page)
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
 buy_label='购买 ↗'
 choice=item.get('purchaseAlternative')
 amount=money(item['subtotalCents'])
 if choice:
  alternative=next(option for option in D['optional'] if option['id']==choice['itemId'])
  price='¥'+E(alternative['unitQuote'])
  buy_label=f'<span data-en="{E(choice["standaloneEn"],quote=True)}">{E(choice["standaloneZh"])}</span>'
  body+=(f'<div class="spec purchase-alternative"><span data-en="{E(choice["en"],quote=True)}">{E(choice["zh"])}</span> '
         f'<a href="{E(alternative["url"],quote=True)}"><span data-en="{E(choice["buyEn"],quote=True)}">{E(choice["buyZh"])}</span> · {price} ↗</a></div>')
  amount=f'<span class="standalone-price">{amount}</span><span class="included-price" data-en="Included">已包含</span>'
 if item.get('photoUrl'):
  photo=E(item['photoUrl'],quote=True)
  body=(f'<div class="purchase-with-photo"><div>{body}</div><a class="purchase-photo" href="{photo}" target="_blank" rel="noopener">'
        f'<img src="{photo}" alt="{E(item["photoAlt"],quote=True)}" width="128" height="128" loading="lazy" decoding="async"></a></div>')
 row_id='optional' if optional and item['id']=='rollers' else item.get('anchorId')
 anchor=f' id="{E(row_id,quote=True)}"' if row_id else ''
 if item['group']=='boards':anchor+=f' data-board-id="{item["id"]}"'
 purchase=link(item['url'],buy_label)
 if item.get('detailsUrl'):
  purchase+=' · '+link(item['detailsUrl'],'装配实拍')
 if item.get('guideUrl'):
  purchase+=' · '+link(item['guideUrl'],'板卡专题')
 if item.get('projectUrl'):
  purchase+=' · '+link(item['projectUrl'],'<span data-en="EDA project">EDA 工程</span>')
 return f'<tr{anchor}><td class="item-name">{body}</td><td class="quantity" data-label="参考采购量">{item["quantity"]} {E(item["unit"])}</td><td class="amount" data-label="小计">{amount}</td><td class="buy">'+purchase+'</td></tr>'

def purchase_table(rows):
 return ('<div class="table-wrap"><table class="shopping-table"><thead><tr>'
         '<th>物品与指定规格</th><th>参考采购量</th><th class="amount">小计</th><th>购买入口</th>'
         '</tr></thead><tbody>'+''.join(rows)+'</tbody></table></div>')

shop=head('01 / SHOPPING DETAILS','我要买什么？','下面就是成品板路线的采购清单：按型号、数量和购买入口准备。','完整参考配置 · 含备料')
shop+=f'<div class="summary-bar"><div><small><span data-priced-count>{QUOTED_COUNT}</span> 项已列价采购参考</small><strong data-base-total>{money(BASE)}</strong><small>已含 HUB ¥69 与香蕉取电板 ¥39，打印费用另计</small></div>'
shop+='<div class="shopping-actions">'+link('#boards','查看采购明细 ↓','btn')+'<button class="btn" id="print-list" type="button" data-en="Print checklist">打印这份清单</button></div></div>'
shop+=f'<div class="check-status"><div class="shopping-progress"><span id="prepared-count">0 / {REQUIRED_COUNT} 项已备齐</span><span><span data-en="Remaining priced items">未勾选的已列价项目合计</span> <strong id="remaining-total">{money(BASE)}</strong></span></div><button id="reset-prepared" type="button">重置勾选</button></div><div class="progress" aria-hidden="true"><span id="prepared-bar"></span></div>'
shop+='<p class="price-note">勾选自己已买到或可复用的物品，进度只保存在这台设备。舵机线按建议购买的根数列出。其他物料的参考采购量含整包备料，实际装机用量可按打印件与走线核对。</p>'
shop+='<nav class="toc" aria-label="采购分类">'+''.join(link('#'+g['id'],purchase_translation(g,'name',E(g['name']))) for g in D['groups'])+link('#printing-kit','打印件与代打')+link('#parts-overview','零件实拍')+'</nav>'
for group in D['groups']:
 optional_items=[item for item in D['optional'] if item.get('group')==group['id']]
 subtotal=group_price(group['id'])
 if any(item.get('includeWhenChecked') for item in optional_items) or any(item.get('purchaseAlternative') and item['group']==group['id'] for item in D['items']):
  subtotal=f'<span data-group-total="{group["id"]}">{subtotal}</span>'
 subtotal_note='（必选小计，选配另计）' if any(not item.get('includeWhenChecked') for item in optional_items) else ''
 shop+=f'<section class="purchase-group" id="{group["id"]}">'
 title=purchase_translation(group,'name',E(group['name']))
 heading=f'<h2>{title} <span class="small">{subtotal}{subtotal_note}</span>'
 if group['id']=='boards':
  heading+=link('#self-solder','手工焊','self-solder-link')+'</h2>'
  shop+='<div class="board-purchase-heading">'+heading+link(PARTS_PURCHASE,'整机零件购买 ↗','btn primary')+'</div>'
 else:shop+=heading+'</h2>'
 rows=[purchase_row(item) for item in D['boards']+D['items'] if item['group']==group['id']]
 rows.extend(purchase_row(item,True) for item in optional_items)
 shop+=purchase_table(rows)+'</section>'
shop+=printing_panel('printing-kit',True)

shop+=parts_overview()+next_page(0)
(OUT/'shopping.html').write_text(shell('shopping.html','我要买什么','Microduck 成品板路线的完整参考采购清单：型号、数量、价格、购买链接和待补项目。',shop,0))
shopping_path=OUT/'shopping.html'
shopping_page=shopping_path.read_text()
import re
shopping_page=re.sub(r'<!-- site-self-solder:start -->.*?<!-- site-self-solder:end -->',lambda _:render_self_solder_fragment(ROOT,D),shopping_page,flags=re.S)
shopping_path.write_text(shopping_page)

assembly=head('02 / ASSEMBLY','我要怎么装？','先看整机结构，再按部位组装，最后接线和核对。','实物图＋按部位查看 3D')
assembly+='''<div class="instruction-grid"><section class="panel" style="margin-top:0"><h2>按这六步完成装配</h2><nav class="toc" aria-label="装配步骤"><a href="#prepare">01 打印与准备</a><a href="#legs">02 两条腿</a><a href="#body">03 躯干与电池仓</a><a href="#head">04 头颈与板卡</a><a href="#wiring">05 接线</a><a href="#check">06 上电前核对</a></nav><div class="actions"><a class="btn primary" href="#prepare">从第一步开始 →</a><a class="btn" href="../assembly.html#wiring-guide">先看接线总图</a></div><p class="small" style="margin-top:16px">每一步都提供需要的部件、对应 3D 视角和完成检查点。3D 可旋转、开盖及爆炸展开。</p></section><figure><img src="../assets/build-robot.jpg" alt="作者完成装配的 Microduck 飞特机器人鸭" width="1536" height="1152"><figcaption>作者实机外观。安装时按自己的打印件、接口版本和机械位置核对。</figcaption></figure></div>'''
assembly+='<section class="chapter" id="prepare"><div class="chapter-head"><span class="number">01</span><h2 data-en="Prepare parts, servos and tools">准备打印件、舵机与工具</h2></div><p class="needed" data-en="Have the print set, 15 HD1910 servos, bearings, screws and assembly tools ready.">备齐打印件、15 只 HD1910 舵机、轴承、螺丝和装配工具。</p><ol><li data-en="Open the 11-plate project in Bambu Studio. Choose plate 2 for the M4 LED face or plate 3 for the non-LED IMX219 face with the flared ToF opening.">在 Bambu Studio 打开整包中的 11 盘 3MF。M4 带灯鸭脸选第 2 盘，无 LED 的 IMX219 鸭脸选第 3 盘，ToF 开窗已改为喇叭口。</li><li data-en="Plate 8 contains the battery holder, standard shells and knee supports. Select plate 7 for a square switch or 10 for a round switch, with the matching cap.">第 8 盘含电池仓、原版左右壳和普通膝支撑。方形开关左壳和键帽选第 7 盘，圆形选第 10 盘。</li><li data-en="Use 90A TPU for plate 9 soles and wheels. For 1 mm aluminium inserts, use plate 11 in place of the standard knee supports on plate 8.">第 9 盘脚底和滑轮用 90A TPU。使用 1 mm 铝合金嵌片时，选第 11 盘的两件嵌腿，取消第 8 盘的普通左右膝支撑。</li><li data-en="Confirm each servo ID and assembly angle before attaching its bracket.">装连接件前，核对每只舵机的 ID 与装配参考角度。</li></ol><div class="actions"><a class="btn primary" href="'+PRINTS+'" data-en="Download the complete RAR">下载完整打印包</a><a class="btn" href="'+MAKERWORLD+'" data-en="MakerWorld print profile">MakerWorld 打印配置</a><a class="btn" href="'+PRINT_GUIDE+'" data-en="Parts and previews for all 11 plates">11 盘选件与打印预览</a><a class="btn" href="start.html#calibration" data-en="Servo preparation and calibration">舵机准备与标定说明</a></div><a class="step-next" href="#legs" target="_self" data-en="Next: assemble the legs ↓">下一步组装两条腿 ↓</a></section>'
assembly+='<section class="chapter" id="legs"><div class="chapter-head"><span class="number">02</span><h2>两条腿：先分清左右和编号</h2></div><p class="needed">需要：左右腿打印件、10–14／20–24 舵机、对应轴承、脚掌与螺丝。</p><p>左右按鸭子自身：右腿从髋到踝为 <strong>10、11、12、13、14</strong>，左腿为 <strong>20、21、22、23、24</strong>。正面观察时，与屏幕左右相反。</p><ol><li>先按腿部分好外壳、连接件、加强板、踝支架和脚掌。</li><li>打开对应腿的 3D 视角，旋转查看关节连接方向；爆炸展开可看打印件的相互位置。</li><li>按实际打印件的孔位与安装图选择螺丝长度，逐段装好；软质脚底使用对应 TPU 件。</li></ol>'+actions(link('../assembly.html?part=left','查看左腿 20–24','btn primary'),link('../assembly.html?part=right','查看右腿 10–14','btn'))+render_photo_group('legs')+'<p class="done">完成标准：两腿 ID 与方向对应，连接件固定，活动时无线束夹压或明显机械干涉。</p><a class="step-next" href="#body">下一步：躯干与电池仓 ↓</a></section>'
assembly+='<section class="chapter" id="body"><div class="chapter-head"><span class="number">03</span><h2>躯干、电池仓、HUB 与 IMU</h2></div><p class="needed">需要：躯干打印件、已选电池仓、HUB、独立 IMU、电池接入配件。</p><ol><li>连接两侧髋部与躯干结构，固定电池仓。</li><li><strong>HUB 平放在 10、20 舵机上方，长边沿机身前后方向。</strong>电源输入及分线端子按实板确认。</li><li><strong>IMU 贴合电池仓背部的主安装板面，J1 总线端子朝上。</strong>核对背板与横条位置后固定。</li><li>HUB V3 全部接口均为 AMP2.0；香蕉取电板也采用 AMP2.0，搭配匹配的成品线即可直插免焊。新版香蕉取电板 ¥39／块，配套成品线直插免焊。当前只提供全 AMP2.0 接口的 HUB V3；接线前按 V3 实板丝印核对极性。</li></ol>'+actions(link('../assembly.html?component=hub','放大查看 HUB','btn primary'),link('https://item.taobao.com/item.htm?id=1095121548583','购买 HUB','btn'),link('../assembly.html?component=imu','放大查看 IMU 与电池仓','btn'))+render_photo_group('body')+'<p class="done">完成标准：电池仓和板卡固定可靠，IMU 贴合主背板、端子朝上，HUB 安装方向正确。</p><a class="step-next" href="#head">下一步：头颈与板卡 ↓</a></section>'
assembly+='<section class="chapter" id="head"><div class="chapter-head"><span class="number">04</span><h2>头颈与鸭脸内部</h2></div><p class="needed">需要：30–34 舵机、头颈打印件、ZERO 3W、HAT、摄像头及配套外围。</p><ol><li>按 30、31、32、33、34 的位置核对颈部、头部和嘴部，安装对应连接件与壳体。</li><li>ZERO 3W 与 HAT 安装在鸭脸内部。先对准 HAT 底部 J4 的 40 针配对座，核对 1 脚和朝向。</li><li>安装摄像头与所需外围，整理线束，给开盖与关节活动留出空间。</li><li>确认线束不被头盖压住后再合盖。</li></ol>'+actions(link('../assembly.html?part=head','查看头颈结构','btn'),link('../assembly.html?component=hat','开盖查看 HAT','btn primary'),link('../assembly.html?component=zero','开盖查看 ZERO 3W','btn'),'<a class="btn" data-en="M4 face board installation ↓" href="#face-m4-install">含集成脸板安装教程 ↓</a>')+render_gallery()+render_hat_wiring()+render_face_m4_gallery()+render_photo_group('neck')+'<p class="done">完成标准：HAT／ZERO 配对座方向正确，摄像头与外围固定，头颈活动时无线束拉扯。</p><a class="step-next" href="#wiring">下一步：接线 ↓</a></section>'
assembly+='<section class="chapter" id="wiring"><div class="chapter-head"><span class="number">05</span><h2>先对连接关系，再对端子信号</h2></div><p class="needed">需要：与板卡版本匹配的三芯线束、电池供电线、HUB（已带缓冲电容）。</p><div class="table-wrap"><table><thead><tr><th>支路</th><th>连接顺序</th></tr></thead><tbody><tr><td>头颈到躯干</td><td>HAT → 34 → 33 → 32 → 31 → 30 → HUB</td></tr><tr><td>右腿</td><td>HUB → 10 → 11 → 12 → 13 → 14</td></tr><tr><td>左腿</td><td>HUB → 20 → 21 → 22 → 23 → 24</td></tr><tr><td>IMU</td><td>HUB → IMU 总线端子 J1</td></tr><tr><td>供电</td><td>电池 → AMP2.0 香蕉取电板（¥39）→ 匹配的成品线 → HUB V3；按实板丝印核对极性</td></tr></tbody></table></div><p>每条总线核对 <strong>GND、电源、DATA</strong>。颜色用于辨认示意，不替代实物针号与信号名；各板接口编号可能不同。</p><p>HUB 已带总电源缓冲电容，用于缓冲舵机瞬时负载，防止瞬时压降导致 ZERO 重启，无需单独采购；装配时核对供电极性。<strong>作者成品 IMU 已烧录 FT6，无需另行烧录；自焊新板、换芯片或维护升级时再使用烧录指南。</strong> 搭配本仓库电池仓并按上述方向安装成品 IMU，可直接使用作者的 IMU 标定参数，减少误标定导致的行走问题。</p>'+actions(link('../assembly.html#wiring-guide','端子与信号对照总图','btn primary'),link(FILE+'docs/ASSEMBLY-NOTES.md','供电与接线注意事项','btn'),link(FILE+'hardware/IMU-FIRMWARE.md','自焊 IMU 烧录','btn'))+'<p class="done">完成标准：线束插入实际端子，供电极性与电容极性已核对，关节活动范围内不夹线。</p><a class="step-next" href="#check">下一步：上电前核对 ↓</a></section>'
assembly+='<section class="chapter" id="check"><div class="chapter-head"><span class="number">06</span><h2>装完先核对，再刷机连接</h2></div><ul><li>舵机位置与 ID 对应，左右腿分清，机械连接固定。</li><li>HAT／ZERO 排针及板卡线束方向正确，电池正负极和电容极性确认。</li><li>IMU 已固定，头盖及各关节不会压线、卡线。</li><li>已准备 TF 卡、读卡器和电脑，下一步使用配套系统镜像与机器人中控。</li></ul><p class="done">装配完成后仍需完成本机舵机标定并核对 IMU 方向，再执行 HOME 与行走。</p></section>'+next_page(1)
(OUT/'assembly.html').write_text(shell('assembly.html','我要怎么装','Microduck 按部位组装与接线步骤，配合实物图、舵机编号、开盖与爆炸 3D 参考。',assembly,1))

# shell() keeps the published first-walk guide. Do not duplicate its network
# settings or download credentials in the shopping-page generator.
(OUT/'start.html').write_text(shell('start.html','我要让鸭子走起来','','',2))

advanced=head('04 / OPTIONAL','进阶玩法：训练自己的动作。','正常复刻无需训练，直接使用配套现成模型即可。只有想自己训练新动作，或想学习强化学习训练流程时，再进入这里。','可选 · 不影响正常复刻')
advanced+='<section class="note-box"><p><strong>只是想装好、让鸭子走起来？完成前三步就够了。</strong>刷入配套镜像、完成本机标定后，即可使用已提供的动作模型。</p>'+actions(link('start.html','回到第三步：让鸭子走起来 →','btn primary'))+'</section>'
advanced+='<section class="panel"><h2>想训练新动作，或了解模型怎么来的</h2><p>使用独立训练中控，选择任务与配方、观察奖励与训练日志、在仿真中评估，再导出模型进行实机验证。训练和日常操控使用不同中控；普通使用打开机器人中控即可。</p>'+actions(link(FILE+'microduck-hd1910/training-console/README.zh-CN.md','阅读训练中控指南','btn primary'),link('../training/','在线体验训练界面','btn'),link(RAW+'versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip','下载训练中控 R1.5.27','btn'))+'<p class="small">在线演示使用模拟数据，不会真正启动训练。实际训练需要 NVIDIA GPU 和 Linux／WSL2，环境准备与操作按训练指南完成。</p></section>'
advanced+='<section class="panel"><h2>从一个任务开始</h2><ol><li>按指南准备训练环境，选择想探索的动作与配方。</li><li>设置训练参数，加入队列并开始；通过曲线和日志观察训练进展。</li><li>保存检查点，在仿真里评估，通过后再导出模型包。</li><li>核对模型部署要求和本机标定，再进行实机验证。</li></ol><p>仿真通过不等于真机已经通过。自己的训练成果、上游代码和教师模型分别遵循对应许可。</p>'+actions(link(FILE+'microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.md','软件与自训模型许可','btn'),link(FILE+'microduck-hd1910/docs/MODEL-PROVENANCE.md','查看已发布模型来源','btn'))+'</section>'
(OUT/'advanced.html').write_text(shell('advanced.html','进阶玩法 · 训练可选','正常复刻无需训练。仅当想自训新动作或学习训练流程时，使用独立训练中控探索进阶玩法。',advanced,3))

sync_first_connection(ROOT)
for filename, *_ in ROUTES:
    keep_section_links_local(OUT / filename)
print('Updated four canonical build pages; homepage and retired routes remain unchanged.')



