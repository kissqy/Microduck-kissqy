"""Shared photo steps for the web assembly route and bilingual Markdown guides."""
from html import escape
from pathlib import Path

STEPS = [
    {
        "slug": "01-tof-mount",
        "zh": ("先固定 ToF 模块", "将 ToF 固定在鸭脸内侧的小板安装位，四根线从侧面引出，给摄像头和上层板卡留出空间。", "按这张模块实拍的朝向，四个接线焊孔自上而下是 VIN、GND、SCL、SDA。"),
        "en": ("Mount the ToF module", "Fasten the ToF module to its mounting points inside the face panel. Route its four wires to the side, leaving room for the camera and the boards above it.", "In this module photo, the four pads used are VIN, GND, SCL and SDA from top to bottom."),
    },
    {
        "slug": "02-camera-ribbon",
        "zh": ("安装 IMX219 与摄像头排线", "摄像头对准鸭脸开孔，按四角安装位固定。将摄像头排线接到 ZERO 的 CSI 接口，确认插入到位、锁扣扣好。", "先选与摄像头版本对应的鸭脸打印件；排线接触面按实际接口确认。"),
        "en": ("Install the IMX219 and its ribbon cable", "Align the camera with the face opening and secure its four mounting points. Connect the camera ribbon to the ZERO's CSI connector and close the latch after seating it fully.", "Choose the face-panel print for your camera variant. Check the actual connector to determine ribbon contact orientation."),
    },
    {
        "slug": "03-zero-clearance",
        "zh": ("固定 ZERO，留出排线弯曲空间", "将 ZERO 装到鸭脸立柱上，参照侧视图检查摄像头与主控之间的间距。排线沿空隙自然折回，避开螺丝和立柱。", "排线不绷紧、不折成死角；核对 40 针排针与 HAT 配对座的朝向。"),
        "en": ("Mount the ZERO and leave room for the ribbon", "Mount the ZERO on the face-panel standoffs. Use this side view to check the space behind the camera. Let the ribbon bend naturally through the gap, clear of screws and standoffs.", "Keep the ribbon relaxed without sharp creases. Check the orientation of the 40-pin header and the HAT's mating socket."),
    },
    {
        "slug": "04-hat-wiring",
        "zh": ("连接 HAT 的 ToF 与喇叭", "四芯 ToF 线束接 HAT J5，喇叭线接 J1。J2、J9 为麦克风接口；外围接好后，再核对 HAT 与 ZERO 的配对朝向。", "按接口编号和信号名核对线序；ToF 与喇叭的完整针序见下方。"),
        "en": ("Connect the ToF and speaker to the HAT", "Connect the four-wire ToF harness to HAT J5 and the speaker lead to J1. J2 and J9 are microphone connectors. Check the mating orientation before joining the HAT and ZERO.", "Match connector numbers and signal names. The ToF and speaker pin tables are below."),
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
<figcaption class="small" data-en="Select the diagram to see it at full resolution.">点图查看高清原图</figcaption>
</figure>
<div>
<h4 data-en="J5 · ToF (SH1.0, 4-pin)">J5 · ToF 测距（SH1.0 / 4P）</h4>
<div class="table-wrap"><table aria-label="HAT J5 ToF"><thead><tr><th scope="col" data-en="J5 pin">J5 针号</th><th scope="col" data-en="HAT signal">HAT 信号</th><th scope="col" data-en="ToF pad">ToF 焊孔</th></tr></thead><tbody>{rows}</tbody></table></div>
<p class="small" data-en="J5 accepts the M4 face board or a separate ToF module. On the module shown in step 01, wire the four labeled pads and leave INT and LPn open.">J5 可接鸭脸集成板，也可接独立 ToF 模块。使用步骤 01 的独立模块时，按表中焊孔名接四根线，INT、LPn 留空。</p>
<h4 data-en="J1 · Speaker (HP1.25, 2-pin)">J1 · 喇叭（HP1.25 / 2P）</h4>
<p class="small" data-en="Pin 1 is SPK_R_P (+). Pin 2 is SPK_R_N (−), the differential speaker output. Keep pin 2 isolated from ground.">① SPK_R_P（＋），② SPK_R_N（−）。② 是喇叭差分输出，勿接 GND。</p>
<p class="small" data-en="J2 is the left microphone and J9 is the right microphone. J13 is the fitted servo bus connector in the diagram. J14 is unpopulated.">J2 接左麦克风，J9 接右麦克风。图中舵机总线使用已装座的 J13，J14 为空焊位。</p>
<a class="btn" href="https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/AMP2.0-VERSION.md#tof-与喇叭实拍接线" data-en="Board pinouts and wiring photo ↗">板卡接口与接线实拍 ↗</a>
</div></div></section>'''


def render_gallery():
    cards = []
    for number, step in enumerate(STEPS, 1):
        title, body, detail = map(escape, step["zh"])
        image = "../assets/head-assembly/" + step["slug"] + ".jpg"
        if number == 4:
            image += "?v=20261109-retouched"
        featured = " head-step--overview" if number == 5 else ""
        photo_style = " head-step__photo--wiring" if number == 4 else ""
        anchor = f' id="{escape(step["anchor"], quote=True)}"' if "anchor" in step else ""
        cards.append(
            f'<article{anchor} class="head-step{featured}">'
            f'<a class="head-step__photo{photo_style}" href="{image}" target="_blank" rel="noopener" aria-label="放大查看：{title}">'
            f'<img src="{image}" alt="步骤 {number}：{title}的实机安装照片" width="1086" height="1448" loading="lazy" decoding="async"></a>'
            '<div class="head-step__copy">'
            f'<span class="head-step__number">{number:02d}</span><h4>{title}</h4>'
            f'<p>{body}</p><p class="head-step__detail">{detail}</p>'
            '</div></article>'
        )
    return (
        '<section class="head-photos" id="head-photos" aria-labelledby="head-photos-title">'
        '<div class="head-photos__heading"><div><p class="eyebrow">HEAD ASSEMBLY / PHOTO GUIDE</p>'
        '<h3 id="head-photos-title">头部安装，跟着五张实拍完成</h3></div>'
        '<span class="badge">ToF · IMX219 · ZERO · HAT</span></div>'
        '<p class="head-photos__intro">从鸭脸内侧开始，按 ToF → 摄像头 → ZERO → HAT → 整理线束的顺序完成。断电后装配，点击照片可放大查看。</p>'
        '<div class="head-photo-grid">' + ''.join(cards) + '</div>'
        '<p class="head-photos__more"><a href="https://github.com/kissqy/Microduck-kissqy/blob/main/docs/HEAD-ASSEMBLY.md">查看完整图文说明 ↗</a> · '
        '<a href="#hat-wiring">查看 HAT 接口与 ToF 线序图 ↓</a></p></section>'
    )


FACE_M4_STEPS = [
    ("01-lens", "装补光灯透镜", "Install the fill-light lens",
     "从鸭脸内侧把透镜压入圆形灯座，确认镜片边缘贴合。中央大孔留给摄像头。",
     "From the inside of the face panel, seat the lens in the round fill-light holder. Leave the large centre opening clear for the camera."),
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
    for step, (slug, title, title_en, text, text_en) in enumerate(FACE_M4_STEPS, 1):
        version, width, height = {
            "01-lens": ("source5", 1200, 800),
            "02-board": ("a33c627d", 1254, 1254),
        }.get(slug, ("studio4", 1200, 800))
        photo = f"../assets/face-m4/install/{slug}.webp?v={version}"
        cards.append(
            '<article class="head-step">'
            f'<a class="head-step__photo" href="{photo}" target="_blank" rel="noopener">'
            f'<img src="{photo}" alt="第 {step} 步实拍：{escape(title)}" '
            f'width="{width}" height="{height}" loading="lazy" decoding="async"></a>'
            '<div class="head-step__copy">'
            f'<span class="head-step__number">{step:02}</span>'
            f'<h4 id="face-m4-step-{step}" data-en="{escape(title_en, quote=True)}">{escape(title)}</h4>'
            f'<p data-en="{escape(text_en, quote=True)}">{escape(text)}</p></div></article>'
        )
    return (
        '<section class="head-photos" id="face-m4-install" aria-labelledby="face-m4-install-title">'
        '<div class="head-photos__heading"><h3 id="face-m4-install-title" '
        'data-en="Face assembly with the M4 integrated board">含集成脸板安装教程</h3></div>'
        '<p class="head-photos__intro" '
        'data-en="For the M4 face board and matching face panel. Disconnect power before assembly. Tap any photo to enlarge it.">'
        '适用于 M4 鸭脸集成板和配套鸭脸面板。先断电再装配，点开实拍可放大看接口与走线。</p>'
        '<p class="head-photos__more"><a href="https://github.com/kissqy/Microduck-kissqy/tree/main/hardware/3d-print-frankenduck" data-en="Choose M4 head parts on plates 1, 2 and 8 →">在整包第 1、2、8 盘选 M4 头部件 →</a></p>'
        '<div class="head-photo-grid">' + ''.join(cards) + '</div></section>'
    )


def render_markdown(language):
    english = language == "en"
    lines = [
        '[简体中文](HEAD-ASSEMBLY.md) | **English**' if english else '**简体中文** | [English](HEAD-ASSEMBLY.en.md)',
        '',
        '# Head assembly and wiring · photo guide' if english else '# 头部安装与接线 · 五步实拍',
        '',
        ('Follow the real assembly photos: ToF → IMX219 → ZERO 3W → HAT → cable routing. Assemble with power disconnected. Select the face-panel print for your IMX219 camera variant.' if english else '从鸭脸内侧开始，按 **ToF → IMX219 → ZERO 3W → HAT → 整理线束** 的顺序完成。断电后装配；鸭脸打印件需与实际 IMX219 摄像头版本对应。'),
        '',
        ('[Open the web photo guide (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [3D head reference](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?part=head#assembly-3d)' if english else '[在线查看五步实拍](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [打开头颈 3D 参考](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?part=head#assembly-3d)'),
        '',
    ]
    lines += ['[M4 head parts in the complete print set · plates 1, 2 and 8](../hardware/3d-print-frankenduck/README.en.md)' if english else '[全套打印包内选 M4 头部件 · 第 1、2、8 盘](../hardware/3d-print-frankenduck/README.md)', '']
    lines += ['[Six-step M4 integrated face board installation](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)' if english else '[含集成脸板安装教程 · 六步实拍](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)', '']
    for number, step in enumerate(STEPS, 1):
        title, body, detail = step[language]
        image = 'assets/head-assembly/' + step['slug'] + '.jpg'
        if number == 4:
            image += "?v=20261109-retouched"
        lines += [f'## {number:02d} · {title}', '', body, '', f'<a href="{image}"><img src="{image}" width="480" alt="{escape(title, quote=True)}" /></a>', '', detail, '']
    image = 'assets/' + HAT_PINOUT_IMAGE
    if english:
        lines += [
            '## ToF and speaker pinout', '',
            'Look at the component side of the AMP2.0 HAT Rev.A with the 40-pin header holes at the top. The four J5 pins below run from top to bottom. Match the labels at both ends.', '',
            f'<a href="{image}"><img src="{image}" width="480" alt="HAT connector locations and J5 ToF pinout, pins 4 to 1 from top to bottom" /></a>', '',
            '| J5 pin | HAT signal | ToF module pad |', '| --- | --- | --- |',
        ]
    else:
        lines += [
            '## ToF 与喇叭针序', '',
            'HAT Rev.A · AMP2.0。元件面朝上，40 针双排孔在上。下表按 J5 从上往下排列，按针号与两端的信号名接线。', '',
            f'<a href="{image}"><img src="{image}" width="480" alt="HAT 接口位置与 ToF 线序，J5 从上往下为 ④ 到 ①" /></a>', '',
            '| J5 针号 | HAT 信号 | ToF 模块焊孔 |', '| --- | --- | --- |',
        ]
    lines.extend(f'| {pin} | {signal} | {pad} |' for pin, signal, pad in J5_PINS)
    if english:
        lines += [
            '', 'J5 (SH1.0 / 4P) accepts a separate ToF module or the M4 face board. Leave INT and LPn open on the separate module shown here.', '',
            'The speaker connects to J1 (HP1.25 / 2P). Pin 1 is SPK_R_P (+) and pin 2 is SPK_R_N (−). Keep the differential speaker output on pin 2 isolated from ground. J2 is the left microphone and J9 is the right microphone.', '',
            '[HAT connector reference and wiring photo](../hardware/AMP2.0-VERSION.en.md#tof-and-speaker-wiring-photo) · [Full build guide](MICRODUCK-BUILD-GUIDE.en.md)',
        ]
    else:
        lines += [
            '', 'J5（SH1.0 / 4P）可接独立 ToF 模块或鸭脸集成板。图示独立模块的 INT、LPn 留空。', '',
            '喇叭接 J1（HP1.25 / 2P）。① SPK_R_P（＋），② SPK_R_N（−）。② 是喇叭差分输出，勿接 GND。J2 接左麦克风，J9 接右麦克风。', '',
            '[HAT 接口与接线实拍](../hardware/AMP2.0-VERSION.md#tof-与喇叭实拍接线) · [返回复刻总教程](MICRODUCK-BUILD-GUIDE.md)',
        ]
    return '\n'.join(lines) + '\n'


if __name__ == '__main__':
    root = Path(__file__).resolve().parents[1]
    for language, filename in [('zh', 'HEAD-ASSEMBLY.md'), ('en', 'HEAD-ASSEMBLY.en.md')]:
        (root / 'docs' / filename).write_text(render_markdown(language))
    print('Rendered Chinese and English head assembly photo guides.')
