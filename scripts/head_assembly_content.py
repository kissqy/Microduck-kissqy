"""Shared photo steps for the web assembly route and bilingual Markdown guides."""
from html import escape
from pathlib import Path

# Each view has its own installation caption. Multiple views share a step number.
STEPS = [
    {
        "views": [
            {
                "slug": "01-tof-r2", "size": (1087, 1447),
                "zh": ("固定独立 ToF R2", "将鸭脸内侧朝上，长直边朝左。让测距面朝向小窗口，白色 4P 插座朝右，用上下两颗螺丝固定小板。", "从正面确认测距窗口没有被面板挡住。"),
                "en": ("Mount the ToF R2 board", "Lay the face panel inside up with the straight edge on the left. Point the sensor through the small window and the white four-pin socket to the right. Secure the top and bottom screws.", "Check from the front that the opening is clear."),
            },
        ],
    },
    {
        "views": [
            {
                "slug": "02a-imx219", "size": (1087, 1447),
                "zh": ("安装 IMX219 摄像头", "把镜头对准中央圆孔，背面 IMX219 字样朝上。让金色排线从下方两根立柱之间引出，再固定摄像头四角。", "从正面检查镜头是否居中，再看排线有没有被板角压住。"),
                "en": ("Fit the IMX219 camera", "Centre the lens in the round opening with the IMX219 marking facing up. Guide the gold ribbon between the two lower posts, then fasten all four corners.", "Check the lens from the front and make sure the board does not pinch the ribbon."),
            },
            {
                "slug": "02b-csi-tof", "anchor": "camera-csi", "size": (1087, 1447),
                "zh": ("接好排线和四芯线", "将右下方 ZERO 3W 的 TF 卡槽面朝上，打开 CSI 锁扣。让排线末端的金手指朝上（背离主板），平直插到底后扣紧。用配套四芯线将 ToF 小板接到右上方 HAT 的 J5。", "图中已高亮金手指。插到底后，大部分金属触点会被插座遮住。两条线都接好后再叠板。"),
                "en": ("Connect the two cables", "Place the ZERO 3W at lower right with the microSD slot facing up. Open the CSI latch. Keep the gold contacts on the end of the ribbon facing up, away from the board. Slide the ribbon straight in until fully seated, then close the latch. Use the supplied four-wire lead to connect the ToF board to J5 on the HAT at upper right.", "The illustration highlights the gold contacts. The connector hides most of them when the ribbon is fully seated. Connect both cables before stacking the boards."),
            },
        ],
    },
    {
        "views": [
            {
                "slug": "03a-zero-mount", "size": (1254, 1254),
                "zh": ("把 ZERO 固定到鸭脸", "让排线自然弯回摄像头与 ZERO 之间。按图将 40 针排针放在上沿，USB-C 接口朝下，对准四根立柱并固定主板。", "四芯线从鸭脸内侧绕出，经过 USB-C 口下方，另一端仍接在 HAT 上。"),
                "en": ("Fasten the ZERO to the panel", "Let the ribbon curve gently between the camera and the ZERO. With the 40-pin header at the top and the USB-C ports at the bottom, fasten the board to all four posts.", "The ToF lead comes from behind the panel, passes below the USB-C port and stays connected to the HAT."),
                "side_view": {
                    "slug": "03-zero-clearance", "anchor": "zero-clearance", "size": (1086, 1448),
                    "zh": ("检查摄像头排线", "扶住 ZERO，让金色排线在摄像头与主板之间自然弯回。拧紧螺丝前，从侧面确认排线没有被立柱或板边夹住。", "图中彩线属于旧版 ToF，ToF R2 的接法见 02B。"),
                    "en": ("Check the camera ribbon", "Hold the ZERO in place and look from the side. Let the gold ribbon loop gently between the camera and the board. Check that the posts and board edges do not pinch it before you tighten the screws.", "The coloured wires are for an older ToF module. For the ToF R2, follow step 02B."),
                },
            },
            {
                "slug": "03b-hat-stack", "size": (1448, 1086),
                "zh": ("对齐排针，叠装 HAT", "将 HAT 在桌面上旋转 180°，让双排焊点朝上沿，白色 J13 插座在左。核对 1 脚，把背面的 J4 排母对准 ZERO 的两排针脚，两端均匀按下。", "从侧面看两块板应平行，四芯线在板边自然弯回，不能夹在板间。"),
                "en": ("Align and seat the HAT", "Turn the HAT 180° on the table so the solder rows are at the top and the white J13 socket is on the left. Check pin 1, align J4 underneath with both rows of pins on the ZERO and press evenly at both ends.", "Check that the boards are parallel and the ToF lead loops freely around the edge."),
            },
        ],
    },
    {
        "slug": "04-hat-wiring",
        "zh": ("核对 ToF 接口，接上喇叭", "确认四芯 ToF 线已接到 HAT J5，再将喇叭线插入 HAT J1。旁边的 J2 和 J9 是麦克风接口。", "按实板丝印核对接口。下方有 HAT 接口图和针序表。"),
        "en": ("Check J5 and connect the speaker", "Check that the ToF lead is seated in J5 on the HAT, then connect the speaker to J1. J2 and J9 are microphone sockets.", "Check the board markings against the connector diagram below."),
    },
    {
        "slug": "05-head-overview", "anchor": "hat-installation",
        "zh": ("装入头壳，整理并固定线束", "将叠装好的 ZERO／HAT 和喇叭装入头部，余线收进两侧空隙，参照照片固定。给舵机、嘴部活动和开盖留出余量。", "合盖前检查：排线不卡立柱，线束不碰活动件，插头未被拉扯。"),
        "en": ("Fit the head shell and secure the wiring", "Fit the stacked ZERO/HAT assembly and speaker into the head. Tuck spare cable into the side gaps and secure it as shown. Leave slack for the servos, mouth and opening the cover.", "Before closing: keep the ribbon clear of standoffs, wiring clear of moving parts, and plugs free of tension."),
    },
]


HAT_PINOUT_IMAGE = "hat-reva-amp20-tof-pinout.webp"
# Component side, 40-pin header at the top. Rows follow the photograph.
J5_PINS = (
    (4, "SCL", "SCL"),
    (3, "SDA", "SDA"),
    (2, "3.3 V", "VIN"),
    (1, "GND", "GND"),
)


def render_hat_wiring():
    image = "../assets/" + HAT_PINOUT_IMAGE
    photo = "../assets/hat-tof-r2-j5.webp?v=20261215-hd"
    rows = "".join(
        f'<tr><td>{pin}</td><td>{signal}</td><td>{pad}</td></tr>'
        for pin, signal, pad in J5_PINS
    )
    return f'''<section id="hat-wiring" class="head-pinout-section" aria-labelledby="hat-wiring-title">
<h3 id="hat-wiring-title" data-en="HAT connectors and ToF pinout">HAT 接口与 ToF 线序</h3>
<p class="small" data-en="HAT Rev.A · AMP2.0. Look at the component side with the 40-pin header holes along the top. Read J5 from top to bottom, pins 4 to 1. Match the pin number and signal at both ends.">HAT Rev.A · AMP2.0。元件面朝上，40 针双排孔在上。J5 从上往下读 ④、③、②、①，接线时核对两端的针号与信号。</p>
<div class="two-col hat-pinout-layout">
<figure class="hat-pinout-figure">
<a href="{image}" target="_blank" rel="noopener"><img src="{image}" width="1465" height="2048" alt="HAT Rev.A 接口位置和 J5 针号，元件面朝上，④ SCL、③ SDA、② 3.3 V、① GND" loading="lazy" decoding="async"></a>
<figcaption class="small" data-en="Select the diagram to see it at full resolution.">点图放大查看</figcaption>
</figure>
<div>
<h4 data-en="J5 · ToF (SH1.0, 4-pin)">J5 · ToF 测距（SH1.0 / 4P）</h4>
<div class="table-wrap"><table aria-label="HAT J5 ToF"><thead><tr><th scope="col" data-en="J5 pin">J5 针号</th><th scope="col" data-en="HAT signal">HAT 信号</th><th scope="col" data-en="Soldered module pad">焊线版 ToF 焊孔</th></tr></thead><tbody>{rows}</tbody></table></div>
<p class="small" data-en="The ToF R2 in step 01 plugs straight into J5 with its four-wire cable. J5 also accepts the M4 face board. The pad names above apply only to a soldered module. Leave INT and LPn open on that version.">第 01 步的 ToF R2 用配套四芯线直插 HAT J5，免焊。J5 也可接 M4 鸭脸集成板。仅焊线版模块需要按表中焊孔名接线，INT、LPn 留空。</p>
<h4 data-en="J1 · Speaker (HP1.25, 2-pin)">J1 · 喇叭（HP1.25 / 2P）</h4>
<p class="small" data-en="Pin 1 is SPK_R_P (+). Pin 2 is SPK_R_N (−), the differential speaker output. Keep pin 2 isolated from ground.">① SPK_R_P（＋），② SPK_R_N（−）。② 是喇叭差分输出，勿接 GND。</p>
<p class="small" data-en="J2 is the left microphone and J9 is the right microphone. J13 is the fitted servo bus connector in the diagram. J14 is unpopulated.">J2 接左麦克风，J9 接右麦克风。图中舵机总线使用已装座的 J13，J14 为空焊位。</p>
<a class="btn" href="https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/AMP2.0-VERSION.md#tof-与喇叭接线图解" data-en="Board pinouts and wiring guide ↗">板卡接口与接线图 ↗</a>
<figure class="hat-pinout-figure hat-tof-link">
<a href="{photo}" target="_blank" rel="noopener"><img src="{photo}" width="1600" height="1390" alt="四芯线连接 HAT 的 J5 和 ToF R2 背面插座，HAT 的 40 针双排孔朝上" loading="lazy" decoding="async"></a>
<figcaption class="small" data-en="HAT J5 and ToF R2 wiring diagram. Check the pin numbers regardless of wire color. Select to enlarge.">接线示意图（点图放大） · 按针号核对，勿按线色判断。</figcaption>
</figure>
</div></div></section>'''


def _label(tag, zh, en, css=""):
    classes = f' class="{css}"' if css else ""
    return f'<{tag}{classes} data-en="{escape(en)}">{escape(zh)}</{tag}>'


def _photo_views(number, step):
    views = step["views"]
    for i, view in enumerate(views):
        letter = chr(65 + i) if len(views) > 1 else ""
        code = f"{number:02d}{letter}"
        yield (code, code), view, view["slug"] + "-white.webp"
        # Keep a side view with its mounting step without renumbering the next view.
        if "side_view" in view:
            side = view["side_view"]
            yield (code + " · 侧视", code + " · Side view"), side, side["slug"] + "-white.webp"


def _view(labels, info, filename):
    image = "../assets/head-assembly/" + filename
    title, body, detail = info["zh"]
    en_title, en_body, en_detail = info["en"]
    width, height = info["size"]
    anchor = f' id="{escape(info["anchor"], quote=True)}"' if "anchor" in info else ""
    return (
        f'<figure{anchor} class="head-view">'
        f'<a class="head-step__photo" href="{image}" target="_blank" rel="noopener">'
        f'<img src="{image}" alt="{escape(title)}" width="{width}" height="{height}" loading="lazy" decoding="async"></a>'
        '<figcaption class="head-step__copy">'
        + (_label('span', *labels, 'head-step__number') if labels[0] != labels[1]
           else f'<span class="head-step__number">{labels[0]}</span>')
        + _label('h4', title, en_title)
        + _label('p', body, en_body)
        + _label('p', detail, en_detail, 'head-step__detail')
        + '</figcaption></figure>'
    )


def render_gallery():
    cards = []
    for number, step in enumerate(STEPS, 1):
        if "views" in step:
            frames = "".join(_view(*entry) for entry in _photo_views(number, step))
            cards.append(f'<article class="head-step head-series head-series--{number}">{frames}</article>')
            continue
        title, body, detail = step["zh"]
        en_title, en_body, en_detail = step["en"]
        image = "../assets/head-assembly/" + step["slug"] + "-white.webp"
        if number == 4:
            detail = '对照「测试接线」页的 HAT 接口图和针序表，核对实板丝印。'
            en_detail = 'Check the board markings against the diagram on the wiring page.'
        photo_style = " head-step__photo--wiring" if number == 4 else ""
        anchor = f' id="{escape(step["anchor"], quote=True)}"' if "anchor" in step else ""
        cards.append(
            f'<article{anchor} class="head-step">'
            f'<a class="head-step__photo{photo_style}" href="{image}" target="_blank" rel="noopener">'
            f'<img src="{image}" alt="{escape(title)}" width="1086" height="1448" loading="lazy" decoding="async"></a>'
            '<div class="head-step__copy">'
            f'<span class="head-step__number">{number:02d}</span>'
            + _label('h4', title, en_title)
            + _label('p', body, en_body)
            + _label('p', detail, en_detail, 'head-step__detail')
            + '</div></article>'
        )
    return (
        '<section class="head-photos" id="head-photos" aria-labelledby="head-photos-title">'
        '<div class="head-photos__heading"><div><p class="eyebrow">HEAD ASSEMBLY / GUIDE</p>'
        '<h3 id="head-photos-title" data-en="Non-LED head assembly in five steps">头部安装 · 无 LED 鸭脸五步图解</h3></div>'
        '<span class="badge">ToF · IMX219 · ZERO · HAT</span></div>'
        '<p class="head-photos__intro" data-en="Use the non-LED face panel from plate 3 with a separate ToF R2 board. Disconnect power first. Select an image to enlarge it. Check the connector markings against the diagram on the wiring page.">选第 3 盘的无 LED 鸭脸，搭配独立 ToF R2 小板。先断电再装配。点击图片可放大，接口和线序请对照实板丝印与「测试接线」页的线序图。</p>'
        '<div class="head-photo-grid">' + ''.join(cards) + '</div>'
        '<p class="head-photos__more"><a href="https://github.com/kissqy/Microduck-kissqy/blob/main/docs/HEAD-ASSEMBLY.md" data-en="Full illustrated guide ↗">查看完整图文说明 ↗</a> · '
        '<a href="wiring.html#hat-wiring" data-en="HAT connectors and ToF pinout →">查看 HAT 接口与 ToF 线序图 →</a></p></section>'
    )


FACE_M4_STEPS = [
    ("01-lens", "装补光灯透镜", "Install the fill-light lens",
     "从鸭脸内侧把透镜压入圆形灯座，大面朝外，边缘贴合灯座。中央大孔留给摄像头。",
     "From inside the face panel, press the lens into the round holder with the wide end facing out. Seat the rim evenly. Leave the large centre opening clear for the camera."),
    ("02-lens-direction", "透镜大的一面朝外", "The wide end faces out",
     "从鸭脸内侧看，应露出凸起的小面，装板后正对补光灯珠。若看到大面，先翻转透镜再装板。",
     "Before mounting the board, look inside the face panel. The raised, narrow end should be visible and face the LED. If you see the wide end, turn the lens over."),
    ("02-board", "装鸭脸集成板", "Mount the face board",
     "将 M4 脸板套入定位柱，让补光灯对准灯座、ToF 对准测距窗口，再固定板卡。带 4P 接口的一面朝向你。",
     "Fit the M4 board onto the posts with the four-pin socket facing you. Align the fill LED with the lens and the ToF sensor with its window, then secure the board."),
    ("03-camera", "装 IMX219 摄像头", "Install the IMX219 camera",
     "先把随板 4P 线插入脸板 J1。将镜头对准中央开孔，固定摄像头四角，让金色排线从板边引出。",
     "Plug the supplied four-pin cable into J1 on the face board. Centre the lens in the opening, fasten the four camera corners and lead the ribbon out past the board edge."),
    ("04-zero", "接排线，装 ZERO 3W", "Connect the ribbon and mount the ZERO 3W",
     "将摄像头排线插入 ZERO 的 CSI 接口并扣好锁扣，再把 ZERO 固定到立柱上。把脸板 4P 线留在侧面。",
     "Seat the camera ribbon in the ZERO’s CSI connector and close the latch. Fasten the ZERO to the standoffs, leaving the face board cable accessible at the side."),
    ("05-hat", "叠装 HAT，接好脸板线", "Fit the HAT and connect the face board",
     "核对 1 脚方向，将 HAT 底部 J4 对准 ZERO 的 40 针排针插合。把脸板 J1 引出的 4P 线插入 HAT J5（ToF）。",
     "Check pin 1, align J4 under the HAT with the ZERO’s 40-pin header and seat the boards together. Plug the four-pin lead from face board J1 into HAT J5 (ToF)."),
    ("06-head", "把鸭脸总成装入头壳", "Fit the assembled face into the head",
     "将整套鸭脸装入头壳，按图将线束收在侧面。合盖前确认排线和插头避开壳边与活动件，给头部转动留出余量。",
     "Fit the assembled face into the head shell and tuck the wiring to the side as shown. Before closing, keep the ribbon and plugs clear of shell edges and moving parts, and leave slack for head movement."),
]


def render_face_m4_gallery():
    cards = []
    for slug, title, title_en, text, text_en in FACE_M4_STEPS:
        # Both views of step 2 precede the camera. Keep the original six step anchors.
        step = int(slug[:2])
        badge = {"02-lens-direction": "02A", "02-board": "02B"}.get(slug, slug[:2])
        detail = slug == "02-lens-direction"
        anchor = ' id="face-m4-lens-detail"' if detail else ""
        heading = "face-m4-lens-title" if detail else f"face-m4-step-{step}"
        alt = "第 2 步 · 鸭脸内侧特写，透镜小面朝补光灯珠，大面朝外" if detail else f"第 {step} 步 · {title}"
        version, width, height = {
            "01-lens": ("0c2822af", 1620, 1080),
            "02-lens-direction": ("bb4500a6", 1440, 1440),
            "02-board": ("a33c627d", 1254, 1254),
        }.get(slug, ("studio4", 1200, 800))
        photo = f"../assets/face-m4/install/{slug}.webp?v={version}"
        cards.append(
            f'<article class="head-step"{anchor}>'
            f'<a class="head-step__photo" href="{photo}" target="_blank" rel="noopener">'
            f'<img src="{photo}" alt="{escape(alt)}" '
            f'width="{width}" height="{height}" loading="lazy" decoding="async"></a>'
            '<div class="head-step__copy">'
            f'<span class="head-step__number">{badge}</span>'
            f'<h4 id="{heading}" data-en="{escape(title_en, quote=True)}">{escape(title)}</h4>'
            f'<p data-en="{escape(text_en, quote=True)}">{escape(text)}</p></div></article>'
        )
    return (
        '<section class="head-photos" id="face-m4-install" aria-labelledby="face-m4-install-title">'
        '<div class="head-photos__heading"><h3 id="face-m4-install-title" '
        'data-en="Face assembly with the M4 integrated board">含集成脸板安装教程</h3></div>'
        '<p class="head-photos__intro" '
        'data-en="For the M4 face board and matching face panel. Disconnect power before assembly. Tap any image to enlarge it.">'
        '适用于 M4 鸭脸集成板和配套鸭脸面板。先断电再装配，点图可放大查看接口与走线。</p>'
        '<p class="head-photos__more"><a href="https://github.com/kissqy/Microduck-kissqy/tree/main/hardware/3d-print-frankenduck" data-en="Choose M4 head parts on plates 1, 2 and 8 →">在整包第 1、2、8 盘选 M4 头部件 →</a></p>'
        '<div class="head-photo-grid">' + ''.join(cards) + '</div></section>'
    )


def render_markdown(language):
    english = language == "en"
    lines = [
        '[简体中文](HEAD-ASSEMBLY.md) | **English** | [Русский](HEAD-ASSEMBLY.ru.md)' if english else '**简体中文** | [English](HEAD-ASSEMBLY.en.md) | [Русский](HEAD-ASSEMBLY.ru.md)',
        '',
        '# Head assembly and wiring · illustrated guide' if english else '# 头部安装与接线 · 五步图解',
        '',
        ('Use this guide for the non-LED IMX219 face panel on plate 3 and the separate ToF R2 board. Disconnect power before assembly. Check the markings on your board against the pinout below.' if english else '适用于第 3 盘的无 LED 鸭脸、IMX219 摄像头和独立 ToF R2 小板。请先断电再装配。接口和线序请对照实板丝印与下方接线图。'),
        '',
        ('[Open the illustrated guide](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [3D head reference](https://kissqy.github.io/Microduck-kissqy/build/model.html?part=head#assembly-3d)' if english else '[在线查看五步图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [打开头颈 3D 参考](https://kissqy.github.io/Microduck-kissqy/build/model.html?part=head#assembly-3d)'),
        '',
    ]
    lines += ['[Print set · plate 3 for the non-LED panel, plates 1, 2 and 8 for M4 head parts](../hardware/3d-print-frankenduck/README.en.md)' if english else '[打印包选件 · 无 LED 鸭脸选第 3 盘，M4 头部件选第 1、2、8 盘](../hardware/3d-print-frankenduck/README.md)', '']
    lines += ['[Six-step M4 integrated face board installation](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)' if english else '[含集成脸板安装教程 · 六步图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)', '']
    for number, step in enumerate(STEPS, 1):
        if "views" in step:
            for labels, view, filename in _photo_views(number, step):
                label = labels[1 if english else 0]
                title, body, detail = view[language]
                image = 'assets/head-assembly/' + filename
                lines += [
                    f'## {label} · {title}', '', body, '',
                    f'<a href="{image}"><img src="{image}" width="480" alt="{escape(title, quote=True)}" /></a>',
                    '', detail, ''
                ]
            continue
        title, body, detail = step[language]
        image = 'assets/head-assembly/' + step['slug'] + '-white.webp'
        lines += [f'## {number:02d} · {title}', '', body, '', f'<a href="{image}"><img src="{image}" width="480" alt="{escape(title, quote=True)}" /></a>', '', detail, '']
    image = 'assets/' + HAT_PINOUT_IMAGE
    if english:
        lines += [
            '## ToF and speaker pinout', '',
            'Look at the component side of the AMP2.0 HAT Rev.A with the 40-pin header holes at the top. The four J5 pins below run from top to bottom. Match the labels at both ends.', '',
            f'<a href="{image}"><img src="{image}" width="480" alt="HAT connector locations and J5 ToF pinout, pins 4 to 1 from top to bottom" /></a>', '',
            '| J5 pin | HAT signal | Soldered ToF module pad |', '| --- | --- | --- |',
        ]
    else:
        lines += [
            '## ToF 与喇叭针序', '',
            'HAT Rev.A · AMP2.0。元件面朝上，40 针双排孔在上。下表按 J5 从上往下排列，按针号与两端的信号名接线。', '',
            f'<a href="{image}"><img src="{image}" width="480" alt="HAT 接口位置与 ToF 线序，J5 从上往下为 ④ 到 ①" /></a>', '',
            '| J5 针号 | HAT 信号 | 焊线版 ToF 焊孔 |', '| --- | --- | --- |',
        ]
    lines.extend(f'| {pin} | {signal} | {pad} |' for pin, signal, pad in J5_PINS)
    if english:
        lines += [
            '', 'The ToF R2 in step 01 plugs into J5 (SH1.0 / 4P) with the supplied cable. J5 also accepts the M4 face board. Only soldered modules use the pad names in the table. Leave INT and LPn open on those modules.', '',
            'The speaker connects to J1 (HP1.25 / 2P). Pin 1 is SPK_R_P (+) and pin 2 is SPK_R_N (−). Keep the differential speaker output on pin 2 isolated from ground. J2 is the left microphone and J9 is the right microphone.', '',
            '[HAT connector reference and wiring guide](../hardware/AMP2.0-VERSION.en.md#tof-and-speaker-wiring-guide) · [Full build guide](MICRODUCK-BUILD-GUIDE.en.md)',
        ]
    else:
        lines += [
            '', '第 01 步的 ToF R2 用配套四芯线直插 HAT J5（SH1.0 / 4P），免焊。J5 也可接 M4 鸭脸集成板。仅焊线版模块需要按表中焊孔名接线，INT、LPn 留空。', '',
            '喇叭接 J1（HP1.25 / 2P）。① SPK_R_P（＋），② SPK_R_N（−）。② 是喇叭差分输出，勿接 GND。J2 接左麦克风，J9 接右麦克风。', '',
            '[HAT 接口与接线图](../hardware/AMP2.0-VERSION.md#tof-与喇叭接线图解) · [返回复刻总教程](MICRODUCK-BUILD-GUIDE.md)',
        ]
    return '\n'.join(lines) + '\n'


if __name__ == '__main__':
    root = Path(__file__).resolve().parents[1]
    for language, filename in [('zh', 'HEAD-ASSEMBLY.md'), ('en', 'HEAD-ASSEMBLY.en.md')]:
        (root / 'docs' / filename).write_text(render_markdown(language))
    print('Rendered Chinese and English head assembly photo guides.')
