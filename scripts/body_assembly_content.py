"""Photo references for the HUB, torso, legs and head/neck connection."""
from html import escape
from pathlib import Path

# Photo numbers are shared between the web guide, both Markdown editions and
# the source WebPs. Use the printed connector IDs even if the harness changes.
TORSO = [
    (("固定两只髋部舵机", "把 10、20 号舵机并排装到金属板背面。两个舵盘从圆孔露出，中心螺丝朝外。", "对照图中下沿，先固定两角的螺丝。中间的长孔留给线束。"),
     ("Mount servos 10 and 20", "Fit the two hip servos behind the metal plate. Both horns come through the round openings with their centre screws facing out.", "Fasten the screws at the two lower corners as shown. Keep the slot clear for the cables.")),
    (("翻到插座这一面", "翻过金属板，找到每只舵机两侧的三针插座。两只舵机的输出轴在同一端。", "靠近长孔的是内侧插座，靠近板边的是外侧插座。"),
     ("Turn the plate over", "Find the two three-pin sockets on each servo. Both output shafts should be at the same end.", "The inner sockets face the slot. The outer sockets face the edges of the plate.")),
    (("把内侧两束线穿过长孔", "每只舵机接两条三芯线。内侧两条穿到舵盘面，外侧两条留在插座面。", "穿过去的两条线留给下一对腿部舵机，外侧两条接 HUB。"),
     ("Pass the inner leads through the slot", "Plug two three-wire leads into each servo. Pass the two inner leads through to the horn side. Keep the outer leads on the socket side.", "The inner leads go to the next two leg servos. The outer leads go to the HUB.")),
    (("接好 HUB 的四路总线", "将两条外侧线接到 HUB，再接上通往躯干 IMU 和头颈的两条线。头颈线要能伸出上方开口。", "CN2–CN5 共用总线，按走线选择端口。另一面的 CN1 只接电源。"),
     ("Wire the four HUB branches", "Connect both outer leads to the HUB. Add the torso IMU lead and a lead long enough to reach the neck through the top opening.", "CN2–CN5 share the bus. Choose ports to suit the routing. CN1 on the other side is for power only.")),
    (("翻转 HUB，先固定一端", "把电容和四个总线插座朝下，CN1 朝上。HUB 跨在两只舵机上方，长边沿机身前后方向。", "把 IMU 线从长孔穿出。先固定图中上方两颗螺丝，下方两孔留给电池仓支架。"),
     ("Turn the HUB over and secure one end", "Face the capacitor and four bus sockets down and CN1 up. Lay the HUB across the servos with its long edges running front to back.", "Pass the IMU lead through the slot. Fit the top two screws shown and leave the other holes for the cradle.")),
    (("把 IMU 固定到电池仓背板", "让独立 IMU 平贴背板，J1 三针插座朝上，靠近横向支架。对齐四角孔位后拧紧。", "对照图中方向，五个焊孔在右侧。用 J1 的位置判断朝向。"),
     ("Mount the IMU on the battery backplate", "Seat the torso IMU flat on the backplate with the three-pin J1 socket at the top, next to the crosspiece. Secure all four corners.", "In this view the five pads are on the right. Use J1 to check the orientation.")),
    (("装上电池仓，连接香蕉取电板", "把电池仓支架对准 HUB 预留的两孔并固定。将自锁开关香蕉板放入顶槽，用配套电源线接到 HUB V3 的 CN1。", "按实板丝印核对 CN1。1 脚留空，2 脚接 VIN，3 脚接 GND。"),
     ("Fit the cradle and connect the power board", "Secure the cradle at the two remaining HUB holes. Seat the switched banana board in the top slot and connect its power lead to CN1 on HUB V3.", "Check CN1 against the board markings. Pin 1 is unused, pin 2 is VIN and pin 3 is GND.")),
    (("翻回舵盘面，接上 IMU", "将从长孔穿出的 IMU 线插入 J1。把先前穿过长孔的两条腿部线分到左右两侧。", "中间一束接 IMU，两侧各留一个插头。线束绕开舵盘和电池滑槽。"),
     ("Turn back to the horn side and plug in J1", "Plug the IMU lead you routed through the slot into J1. Separate the two leg leads to the left and right.", "The middle lead goes to the IMU. Leave one free plug per side, clear of the horns and battery rails.")),
    (("选配套的左壳和键帽", "图中是圆形按键。对照左壳上的开孔，准备形状相同的 TPU 键帽。", "圆形用第 10 盘，方形用第 7 盘，两种都配第 8 盘右壳。普通取电板用第 8 盘原版左右壳，跳过键帽，按第 11、13 步对位合壳。"),
     ("Match the left shell and button cap", "The photo shows the round switch. Match the TPU cap to the opening in the left shell.", "Use plate 10 for round or 7 for square, with the right shell from plate 8. For the plain board, use both original shells from plate 8 and follow steps 11 and 13 without a button.")),
    (("从左壳内侧装入键帽", "把按压面从内侧推向壳外，让方形底边贴合内槽，中央凹口朝向开关。", "看图中右下角，底边要平放在槽内。翻到外侧，确认按压面能自由移动。"),
     ("Insert the cap from inside", "Push the button face out through the opening. Seat the square flange in the recess with its centre pocket facing the switch.", "Check the lower-right corner of the photo. The flange should sit flat and the button should move freely.")),
    (("对准两根香蕉插针", "从电池仓内侧看，绿色取电板要落在定位槽里，两根金色插针分别从缺口伸入电池仓。", "确认两根插针都没有被壳边顶歪，电池滑入的位置没有线束。"),
     ("Check both banana pins", "Look into the battery bay. Seat the green board in its groove with one gold pin projecting through each cutout into the bay.", "Neither pin should press against the shell. Keep the battery slide clear.")),
    (("先扣上带按键的左壳", "让键帽内侧凹口对准开关，再把左壳贴到总成上。电源线在壳内自然弯回 HUB。", "把头颈线引出上方开口，确认键帽没有偏到开关旁边。"),
     ("Fit the left shell first", "Align the recess in the cap with the switch and seat the shell against the assembly. Let the power cable curve back to the HUB.", "Bring the neck cable out through the top. Make sure the cap is centred over the switch.")),
    (("合上右壳，检查接缝", "把两侧壳体对齐后再固定。检查上方开口、两侧出线口和壳体接缝，确保没有夹线。", "开关版在断电状态下按两次键帽，确认能锁定、释放，壳边不蹭键帽。"),
     ("Close the right shell", "Align the halves before tightening. Check that no cable is pinched at the top opening, side exits or seam.", "With power disconnected, press the switched version twice to check that it latches and releases without rubbing.")),
    (("把轴承装进两只髋部支架", "把轴承平稳压入黑色支架的圆形座。左边看侧面，右边看正面。", "从侧面看，轴承边缘应与座面平行。检查两只轴承都能顺畅转动。"),
     ("Seat the bearings in the hip brackets", "Press each bearing evenly into its circular seat. The left example shows the side and the right example shows the face.", "Check that each bearing sits level and turns smoothly.")),
    (("将两只支架固定到舵盘", "轴承侧朝向金属板，支架对准左右舵盘。每侧用四颗螺丝固定，对角逐步拧紧。", "两侧腿部线从支架旁引出，留在外面，避开轴承和螺孔。"),
     ("Fasten the brackets to the horns", "Face the bearings toward the metal plate. Align each bracket with its horn and tighten four screws per side in a cross pattern.", "Bring the two leg leads out beside the brackets, away from the bearings and screw holes.")),
    (("先装一侧腿部舵机", "对照图中空支架的孔位，将下一只舵机装到支架上。先对准中心孔，再固定两侧。", "图中左侧已装，右侧留空作对照。实际左右按鸭子自身判断。"),
     ("Fit one leg servo first", "Use the empty bracket as a guide. Align the centre hole of the next servo, then fasten the two sides.", "The left of the photo shows the installed servo. Use the robot’s own left and right for the IDs.")),
    (("装好另一侧，接上两条腿部线", "两只舵机镜像安装。将第 03 步留下的两条线分别绕到同侧外边，插入外侧插座。", "右腿 10 接 11，左腿 20 接 21。内侧两个插座留给后续腿部连接。"),
     ("Mirror the second servo and connect both legs", "Mount the other servo as a mirror image. Loop the leads from step 03 around their respective sides and plug them into the outer sockets.", "Connect 10 to 11 on the right and 20 to 21 on the left. Leave both inner sockets free for the rest of each leg.")),
    (("翻到正面，核对两只舵盘", "两只圆形舵盘都应朝向你，靠近上方的轴承。核对中心螺丝和两侧安装方向。", "盖板装上前，确认两侧线束都避开舵盘和支架的活动范围。"),
     ("Check the front of both horns", "Both circular horns should face you near the bearings above them. Check the centre screws and the orientation on each side.", "Before fitting the plates, make sure the leads clear the moving horns and brackets.")),
    (("装上两侧盖板", "让舵盘从盖板圆孔露出，两侧各固定四角螺丝。保留上方伸出的头颈线。", "最后检查舵盘不蹭盖板、轴承转动顺畅、关节活动时线束不会绷紧。"),
     ("Fit both cover plates", "Centre each opening over its horn and fasten all four corners of each cover. Leave the neck lead accessible at the top.", "Check that both horns clear the covers, the bearings turn smoothly and the cables have slack throughout the motion.")),
]

# Each row specifies the first/last step and default WebP dimensions.
PHASES = [
    ('body-photos', '髋部舵机与 HUB 分线', 'Hip servos and HUB wiring',
     [(1, 2, 1440, 960), (3, 5, 1280, 1280)]),
    ('imu-installation', '电池仓、IMU 与取电板', 'Battery cradle, IMU and power board',
     [(6, 8, 1280, 1280)]),
    ('body-shell', '键帽与躯干合壳', 'Button cap and shell',
     [(9, 10, 1440, 1080), (11, 13, 1280, 1280)]),
    ('hip-brackets', '髋部轴承与腿部舵机', 'Hip bearings and leg servos',
     [(14, 15, 1440, 1080), (16, 19, 1200, 1500)]),
]
INTRO = (
    '舵机编号、回中后，断开外接电源并取下电池。按接口丝印和针号接线，不按线色判断。点图可放大。接口、针序和孔位以实物及接线图为准。',
    'After setting the servo IDs and centre positions, disconnect external power and remove the battery. Follow pin numbers and connector markings, never wire colours. Select an image to enlarge it. Verify the connectors, pin order and mounting holes against your parts and the wiring diagram.',
)
PLAIN = ('普通香蕉板（无开关）接法', 'Plain banana board without a switch')


# Leg photos 01–13 precede the torso, 14–16 follow its exposed hip horns.
LEG_STEPS = [
    (("把两只舵机固定到侧板", "每条腿用一块 L 形金属板。上端装髋俯仰舵机，右 12、左 22。下端装膝舵机，右 13、左 23。", "将舵盘朝上摆成镜像。下方两个舵盘朝外，长方形窄孔靠内。每块板用四颗螺丝固定。"),
     ("Mount two servos per plate", "Fit the hip pitch servo at the top of each L-shaped plate (right 12, left 22) and the knee at the bottom (right 13, left 23).", "With horns up, mirror the plates. The lower horns sit on the outside and the narrow slots face in. Use four screws per plate.")),
    (("装上髋部短支架", "把白色短支架的圆头对准上端舵盘，另一端带轴承的部分向上立起。", "每侧用四颗螺丝对角拧紧，检查圆头与舵盘贴合。"),
     ("Fit the short hip brackets", "Place the round end of each short white bracket over the upper horn. The bearing at the free end stands upright.", "Tighten the four screws on each side in a cross pattern. Check that the bracket sits flush on the horn.")),
    (("从背面看短支架朝向", "把两组舵机翻过来并排摆好。让两个短支架的空端相对，核对左右是否镜像。", "空端的孔先留着，合装时分别接躯干上的 11、21 号舵机。"),
     ("Check the back of each bracket", "Turn both assemblies over and place them side by side. The two free ends should point toward each other.", "Leave these holes open. They connect to torso servos 11 and 21 when the legs are fitted.")),
    (("把长支架装到膝部", "回到舵盘面。长支架的宽圆头对准膝舵盘，每边用四颗螺丝固定。细端朝脚掌。", "长支架中段两侧的小孔先留空，下一步从侧面检查贴合情况。"),
     ("Attach the lower leg brackets", "Return to the horn side. Fit the wide end of each long bracket onto the knee horn with four screws. Point the narrow end toward the foot.", "Leave the two small holes midway down each bracket open. Check the fit from the side next.")),
    (("检查长支架侧面", "从侧面看，白色长支架应贴着膝部轴承，左右两根的窄端都朝下。", "选装合金鸭腿时，用第 11 盘的新版支架。螺丝沉孔已改进，可降低孔边开裂风险。装脚踝舵机前，确认嵌片贴平、边缘没有翘起。"),
     ("Check the side profile", "Look along the knee bearing. Each white bracket should sit flat against it, with the narrow end pointing down.", "For aluminium inserts, use the revised brackets on plate 11. The new screw recesses help prevent cracks. Check that each insert sits flush before fitting the ankle servos.")),
    (("装入脚踝舵机", "把右腿 14 号、左腿 24 号舵机分别放到长支架背面。对准中段两侧的小孔，拧入螺丝。", "踝部输出轴靠近脚掌，三针插座露在外面。两侧舵机的安装方向互为镜像。"),
     ("Fit the ankle servos", "Place servo 14 on the right and 24 on the left behind the long brackets. Fasten through the two small holes halfway down each bracket.", "The output shafts sit near the feet. Keep the three-pin sockets accessible and mirror the two sides.")),
    (("把小轴承压入脚掌侧片", "将两片橙色三角侧片平放。小轴承对准圆座，沿外圈均匀压入。", "从侧面看一圈，轴承边缘应与座面平行，不能一边高一边低。"),
     ("Seat the foot bearings", "Lay the two orange triangular side pieces flat. Centre a small bearing in each recess and press evenly around the outer ring.", "Look across the rim. Each bearing should sit level all the way around.")),
    (("将侧片嵌进脚掌", "把带轴承的侧片下沿对准脚掌长槽，让整条底边落进槽里。", "从脚掌侧面检查两端。底边贴平后，侧片不应有一角翘在槽外。"),
     ("Seat each side piece in its foot", "Line up the lower edge of the bearing support with the long groove in the foot. Seat the full length of the edge.", "Check both ends from the side. Neither corner should sit on top of the groove.")),
    (("开口朝上，分清左右脚", "把脚掌开口朝上并排摆好。两只轴承相对，带四个固定孔的侧壁分别朝外。", "对照脚掌内侧，每只脚槽底各有一颗固定螺丝。"),
     ("Check the left and right feet", "Set both feet open side up. The bearings face each other and the sides with four mounting holes face out.", "Look inside each foot for the single retaining screw in the base.")),
    (("让白色轴头对准轴承", "将踝舵机放进橙色脚掌的两片侧壁之间。把长支架末端的白色轴头移到轴承中心。", "图中白色轴头还在轴承上方。先对准，暂不拧另一面的螺丝。"),
     ("Align the white pivot", "Place the ankle servo between the two sides of the foot. Guide the white pivot at the end of the long bracket toward the bearing centre.", "Here the pivot is still above the bearing. Leave the opposite side unfastened until the pivot is seated.")),
    (("确认两边轴头都已入座", "让白色轴头进入轴承内圈。装好后，从轴承这一侧能看到白色圆面和中间的小孔。", "对照两只脚的轴心位置。若仍能看到空的轴承内圈，回到上一步重新对准。"),
     ("Check that both pivots are seated", "Seat each white pivot in its bearing. The white circular face and its small centre hole should be visible inside the metal ring.", "Compare both ankles. If the bearing still looks empty, realign the pivot before fastening.")),
    (("翻面固定脚掌与舵盘", "翻到踝舵盘一侧。对准橙色侧壁上的四个小孔，每只脚各拧入四颗螺丝。", "四颗螺丝围着中心孔，中心孔保持露出。检查另一面的白色轴头仍在轴承内。"),
     ("Fasten the feet to the horns", "Turn to the ankle horn side. Align the four small holes in each orange side wall and fit four screws per foot.", "Keep the centre opening clear. On the opposite side, check that the pivot is still seated.")),
    (("套好白色 TPU 鞋套", "将白色鞋套包住橙色脚底，沿四周压平。两只脚并排，检查鞋边是否卷起。", "断电接好同侧舵机线。右腿 12 → 13 → 14，左腿 22 → 23 → 24。12、22 的上口留给躯干。"),
     ("Fit the white TPU soles", "Stretch a white TPU cover over each orange foot. Press around the edges and check that the lips are flat.", "With power off, wire right 12 → 13 → 14 and left 22 → 23 → 24. Reserve the upper sockets of 12 and 22 for the torso.")),
    (("把双腿接到躯干舵盘", "将两只短支架的空端对准躯干盖板露出的舵盘。右腿接 11 号，左腿接 21 号，每侧用四颗螺丝固定。", "将 11、21 的内侧插座分别接到 12、22 的上口。头颈线从躯干上方引出。"),
     ("Attach both legs to the torso", "Fit the free ends of the short brackets to the exposed hip horns. Attach the right leg to 11 and the left to 21 with four screws each.", "Connect the inner sockets of 11 and 21 to the upper sockets of 12 and 22 respectively. Bring the neck lead out at the top.")),
    (("从电池仓一侧检查走线", "翻到电池仓这一面。沿两条腿检查线束，让跨过髋、膝和脚踝的线保留自然弯曲的余量。", "线束避开电池滑槽、轴承和支架夹缝。左右各走一条支路，不要跨接到另一条腿。"),
     ("Inspect routing from the battery side", "Turn the battery cradle toward you. Follow each cable down the leg and leave a gentle loop across the hip, knee and ankle.", "Avoid the battery rails, bearings and bracket gaps. Keep each leg on its own branch.")),
    (("对照膝盖板，检查弯腿余量", "图中弯起的腿已装白色膝盖板，另一侧露出舵机供对照。理好线再装盖板，避免把线压在板边。", "断电轻弯两侧膝关节，确认线束不绷紧、盖板不蹭脚掌。图中的颈部在下一章安装。"),
     ("Check knee cover clearance", "The bent leg shows the white knee cover. The opposite side is uncovered for comparison. Route the cables clear of the edges before fitting the covers.", "With power off, gently bend each knee. Check for cable tension and contact with the foot. The neck shown here is covered in the next chapter.")),
]
LEG_PHASES = [
    ('leg-photos', '双腿装配 · 腿架与舵机', 'Leg assembly · brackets and servos',
     [(1, 3, 1280, 1280), (4, 6, 1280, 1280)]),
    ('leg-feet', '脚掌与轴承', 'Feet and bearings', [(7, 9, 1280, 1280)]),
    ('leg-ankles', '脚踝与鞋套', 'Ankles and TPU soles', [(10, 11, 1280, 1280), (12, 13, 1440, 1152)]),
]
JOIN_PHASES = [
    ('leg-join', '双腿并入躯干', 'Join both legs to the torso', [(14, 16, 1200, 1500)]),
]
LEG_INTRO = (
    '左右以鸭子自身为准。舵机编号并回中后，断开外接电源，取下电池。先完成双腿 01–13，再装躯干，最后合装双腿。点图可放大，孔位和插座方向请对照实物核对。',
    'Use the robot’s own left and right. Set the IDs and centre the servos, then unplug power and remove the battery. Complete leg steps 01–13, build the torso, then join the legs. Select an image to enlarge it. Verify the holes and connector orientation on your parts.',
)
JOIN_INTRO = (
    '完成双腿第 13 步和躯干第 19 步后再合装。保持断电，先认准上方伸出的头颈线和下方两个露出的舵盘。',
    'Complete leg step 13 and torso step 19 first. Keep power disconnected. Locate the neck lead at the top and the two exposed horns below.',
)


def bilingual(zh, en):
    return f'<span data-en="{escape(en, quote=True)}">{escape(zh)}</span>'


def studio_image(number, *, leg):
    part = 'leg' if leg else 'torso'
    return f'assets/body-assembly/{part}-{number:02d}-studio.webp'


def photo_card(number, width, height, *, leg):
    zh, en = (LEG_STEPS if leg else TORSO)[number - 1]
    title, body, check = [bilingual(*pair) for pair in zip(zh, en)]
    image = studio_image(number, leg=leg)
    frame = ''
    if leg:
        anchor = f'leg-{number:02d}'
    else:
        image += "?v=level1" if number == 17 else "?v=soft1"
        # Keep the supplied photo intact inside the same square frame as steps 06 and 08.
        if number == 7:
            width, height = 1114, 1150
            frame = ' style="aspect-ratio:1;object-fit:contain"'
        anchor = {4: 'hub-installation', 7: 'switch-board', 8: 'imu-wiring'}.get(number, f'torso-{number:02d}')
    return (
        f'<article class="head-step" id="{anchor}">'
        f'<a class="head-step__photo" href="../{image}" target="_blank" rel="noopener">'
        f'<img src="../{image}" width="{width}" height="{height}"{frame} alt="{escape(zh[0])}" loading="lazy" decoding="async"></a>'
        '<div class="head-step__copy">'
        f'<h4><span class="head-step__number">{number:02d}</span>{title}</h4>'
        f'<p>{body}</p><p class="head-step__detail">{check}</p>'
        '</div></article>'
    )


def render_phases(phases, intro, *, leg=False):
    parts = []
    for anchor, zh, en, rows in phases:
        first, last = rows[0][0], rows[-1][1]
        parts.append(
            f'<section class="head-photos body-photos" id="{anchor}" aria-labelledby="{anchor}-title">'
            f'<div class="head-photos__heading"><h3 id="{anchor}-title">{bilingual(zh, en)}</h3>'
            f'<span class="badge">{first:02d} – {last:02d}</span></div>'
        )
        if anchor == phases[0][0]:
            parts.append(f'<p class="head-photos__intro">{bilingual(*intro)}</p>')
        for start, end, width, height in rows:
            parts.append(f'<div class="head-photo-grid torso-row-{end - start + 1}">')
            parts.extend(photo_card(i, width, height, leg=leg) for i in range(start, end + 1))
            parts.append('</div>')
        if anchor == "imu-installation":
            parts.append('<details id="banana-installation" class="torso-plain">'
                         f'<summary>{bilingual(*PLAIN)}</summary><div class="head-photo-grid">')
            for step in STEPS:
                if step['group'] != 'plain':
                    continue
                title, text, note = [bilingual(*pair) for pair in zip(step['zh'], step['en'])]
                if 'project_url' in step:
                    note += f' <a href="{step["project_url"]}" data-en="EasyEDA project">嘉立创 EDA 工程</a>'
                    note += f' · <a href="{step["personal_use_license_url"]}" data-en="Personal non-commercial use">个人非商业复刻许可</a>'
                img = step['image']
                w, h = (1447, 1087) if step.get('landscape') else (1087, 1447)
                parts.append(
                    f'<article class="head-step"><a class="head-step__photo" href="{img}" target="_blank" rel="noopener">'
                    f'<img src="{img}" width="{w}" height="{h}" alt="{escape(step["zh"][0])}" loading="lazy" decoding="async"></a>'
                    f'<div class="head-step__copy"><h4>{title}</h4><p>{text}</p><p class="head-step__detail">{note}</p></div></article>'
                )
            parts.append('</div></details>')
        parts.append('</section>')
    return ''.join(parts)


ROLLER_TITLE = ("滑轮鞋安装（选装）", "Fitting roller skates (optional)")
ROLLER_INTRO = (
    "换装前先断电并取下电池。新版轮架和普通鞋底共用橙色上座。每只脚只需拆一颗固定螺丝、松开卡扣，脚踝舵机留在原位。",
    "Disconnect power and remove the battery. The new skate frames and flat soles share the orange upper mounts. Remove one screw per foot and release the tabs. Leave the ankle servos in place.",
)
ROLLER_STEPS = [
    (("拆下普通鞋底", "拧下每只脚底部的固定螺丝，松开卡扣，取下带格栅的鞋底。", "收好两颗螺丝。舵盘侧面的四颗螺丝不用拆。"),
     ("Remove the flat soles", "Remove the retaining screw from the base of each foot. Release the tabs and lift off the ribbed soles.", "Keep both screws. Leave the four screws on each servo horn in place.")),
    (("备好轮架和滑轮", "取出第 4 盘的左右轮架、第 9 盘的四个 90A TPU 滑轮和 623ZZ 轴承。", "核对轴承尺寸，内径 3 mm、外径 10 mm、厚 4 mm。"),
     ("Gather the parts", "Use the left and right frames from plate 4, four 90A TPU wheels from plate 9 and 623ZZ bearings.", "Check the bearing dimensions. The bore is 3 mm, the outside diameter is 10 mm and the width is 4 mm.")),
    (("把轴承压入轮心", "将滑轮平放，轴承对准中心孔，沿外圈均匀按压到位。", "从侧面看，轴承应平整。发现歪斜先取出再对正。"),
     ("Seat the bearings", "Lay each wheel flat. Centre the bearing over the bore and press evenly on the outer race until seated.", "Check from the side. If a bearing sits at an angle, remove it and realign it.")),
    (("装好前后轮", "把滑轮放入轮架两端的叉口，对齐轴承内孔和轮架轴孔，装好轮轴螺丝。", "每个轮架前后各一轮。用手拨动，检查轮侧是否蹭到支架。"),
     ("Fit the front and rear wheels", "Place a wheel in each fork. Align the bearing bore with the axle holes and fit the axle screw.", "Each frame takes two wheels. Spin each one by hand and check that it clears the fork.")),
    (("对准左右脚掌", "将两个轮架开口朝上，分别摆在对应的脚掌下。先对齐卡扣，再看固定孔能否重合。", "孔位对不上时，先核对左右和前后方向。"),
     ("Match each frame to its foot", "Place the frames open side up below the corresponding feet. Line up the tabs, then check that the screw holes match.", "If the holes do not line up, check the left and right frames and their orientation.")),
    (("扣紧并检查滚动", "将轮架扣入上座，装回两颗固定螺丝。扶稳机身，在平面上轻轻前后推。", "确认四个轮子都能顺畅滚动，轮架不松动，线束不碰轮子。"),
     ("Secure the frames and test", "Clip the frames into the mounts and refit the two retaining screws. Support the robot and gently roll it back and forth on a flat surface.", "All four wheels should turn freely. Check that the frames are secure and the wires clear the wheels.")),
]
ROLLER_VIEWS = [
    ("正面站姿", "Standing, front view"),
    ("双腿展开", "Wide stance"),
    ("滑轮鞋站姿近照", "Standing, close-up"),
    ("收腿坐姿", "Seated with legs folded"),
]
ROLLER_GALLERY = ("滑轮实拍与整机姿态", "Skating video and poses")
ROLLER_VIDEO = ("滑轮实机视频", "Microduck on roller skates")
ROLLER_CLIP = "e632c6ce-6776-480d-af0c-d7d860c76e9b"
ROLLER_URL = f"https://github.com/user-attachments/assets/{ROLLER_CLIP}"
ROLLER_MODE = ("装好后，如何切换滑轮模式？", "How do I switch to roller mode?")


def roller_image(number):
    style = 'studio' if number <= 8 else 'scene'
    return f'assets/body-assembly/roller-{number:02d}-{style}.webp'


def roller_demo():
    return (
        '<article class="head-step skate-film" id="roller-demo" data-media-card>'
        '<video controls playsinline preload="none" width="540" height="960" '
        'aria-labelledby="roller-demo-title" data-standalone-video '
        f'poster="../assets/showcase/video-posters/{ROLLER_CLIP}.webp" src="{ROLLER_URL}"></video>'
        '<div class="head-step__copy">'
        f'<h3 id="roller-demo-title">{bilingual(*ROLLER_VIDEO)}</h3>'
        f'<a href="{ROLLER_URL}" target="_blank" rel="noopener noreferrer" '
        'data-en="Open original video ↗">打开原视频 ↗</a>'
        '<p class="media-error" hidden data-en="Video unavailable. Open the original video to watch.">'
        '视频暂未加载成功，可打开原视频查看。</p></div></article>'
    )


def render_rollers():
    parts = [
        '<section class="page-head" id="roller-shoes"><div>',
        '<p class="eyebrow">MICRODUCK · 02D / ROLLER SKATES</p>',
        '<h1 data-en="Fitting roller skates">滑轮安装教程</h1>',
        f'<p class="lead">{bilingual(*ROLLER_INTRO)}</p>'
        '<div class="actions">'
        '<a class="btn" href="../topics/printing.html#download" data-en="Print the frames and wheels · Plates 4 and 9">轮架和滑轮打印指南</a>'
        '<a class="btn" href="shopping.html#roller-skates" data-en="Quick-change skates · ¥96">易拆装滑轮鞋 · ¥96</a>'
        '</div></div></section>',
    ]
    sections = [
        ('roller-prepare', ('拆下鞋底，压入轴承', 'Remove the soles and fit the bearings'), 1, 3),
        ('roller-fit', ('装好轮架，检查滚动', 'Mount the frames and check the wheels'), 4, 3),
        ('roller-poses', ROLLER_GALLERY, 7, 4),
    ]
    for anchor, label, first, count in sections:
        parts.append(f'<section class="chapter torso-guide" id="{anchor}">')
        parts.append(f'<div class="chapter-head"><h2>{bilingual(*label)}</h2></div>')
        if anchor == 'roller-poses':
            parts.append('<div class="head-photo-grid skate-showcase">')
            parts.append(roller_demo())
        else:
            parts.append(f'<div class="head-photo-grid torso-row-{count}">')
        for i in range(first, first + count):
            image = roller_image(i)
            if i <= len(ROLLER_STEPS):
                title, body, check = zip(*ROLLER_STEPS[i - 1])
                heading = f'<span class="head-step__number">{i:02d}</span>{bilingual(*title)}'
                copy = f'<p>{bilingual(*body)}</p><p class="head-step__detail">{bilingual(*check)}</p>'
                if i == 2:
                    copy += '<p><a href="shopping.html#roller-frame-screws" data-en="M2.6×12 frame screws · Optional">M2.6×12 支架螺丝 · 选配</a></p>'
            else:
                title = ROLLER_VIEWS[i - len(ROLLER_STEPS) - 1]
                heading, copy = bilingual(*title), ''
            parts.append(
                f'<article class="head-step" id="roller-{i:02d}">'
                f'<a class="head-step__photo" href="../{image}" target="_blank" rel="noopener">'
                f'<img src="../{image}" width="1086" height="1448" alt="{escape(title[0])}" loading="lazy" decoding="async"></a>'
                f'<div class="head-step__copy"><h3>{heading}</h3>{copy}</div></article>'
            )
        parts.append('</div></section>')
    parts.append(
        '<section class="page-next"><div><small data-en="Next">下一步</small>'
        '<strong data-en="Switch to roller mode">切换滑轮模式</strong></div>'
        '<a class="btn primary" target="_self" href="start.html#roller-mode" '
        'data-en="View controls →">查看操作方法 →</a></section>'
    )
    return '\n'.join(parts)


def roller_markdown(english):
    def photo(i, title, width):
        image = roller_image(i)
        return f'<a href="{image}"><img src="{image}" width="{width}" alt="{escape(title)}" /></a>'

    lines = [f'<details><summary>{ROLLER_TITLE[english]}</summary>', '', ROLLER_INTRO[english], '']
    store = 'https://kissqy.github.io/Microduck-kissqy/build/shopping.html?lang=' + ('en' if english else 'zh')
    skates = ('易拆装滑轮鞋 · ¥96', 'Quick-change skates · ¥96')[english]
    screws = ('M2.6×12 支架螺丝 · 选配', 'M2.6×12 frame screws · Optional')[english]
    lines += [f'[{skates}]({store}#roller-skates) · [{screws}]({store}#roller-frame-screws)', '']
    for i, step in enumerate(ROLLER_STEPS, start=1):
        title, body, check = step[english]
        lines += [f'### {i:02d} · {title}', '', body, '', photo(i, title, 400), '', check, '']
    lines += [f'### {ROLLER_GALLERY[english]}', '',
              f'<video aria-label="{ROLLER_VIDEO[english]}" src="{ROLLER_URL}" controls></video>', '']
    for i in range(0, len(ROLLER_VIEWS), 2):
        left, right = [title[english] for title in ROLLER_VIEWS[i:i + 2]]
        lines += [f'| {left} | {right} |', '| --- | --- |',
                  f'| {photo(i + 7, left, 300)} | {photo(i + 8, right, 300)} |', '']
    lang = 'en' if english else 'zh'
    url = f'https://kissqy.github.io/Microduck-kissqy/build/start.html?lang={lang}#roller-mode'
    return lines + [f'[{ROLLER_MODE[english]}]({url})', '', '</details>', '']


def render_legs():
    return (
        '<div class="torso-guide">'
        + render_phases(LEG_PHASES, LEG_INTRO, leg=True)
        + '<div class="actions"><a target="_self" class="btn" href="#leg-join" '
          'data-en="Torso ready? Join both legs · 14–16 ↓">已装好躯干？直接合装双腿 · 14–16 ↓</a></div>'
        + '</div>'
    )


def render_torso():
    return (
        '<div class="torso-guide">'
        + render_phases(PHASES, INTRO)
        + render_phases(JOIN_PHASES, JOIN_INTRO, leg=True)
        + '<p class="head-photos__more"><a href="https://github.com/kissqy/Microduck-kissqy/blob/main/docs/BODY-ASSEMBLY.md" data-en="Full illustrated torso, leg and neck guide ↗">查看躯干、双腿与头颈完整图解 ↗</a></p></div>'
    )


def phase_markdown(english, phases, intro, *, leg=False):
    lines = [intro[english], '']
    steps = LEG_STEPS if leg else TORSO
    for anchor, zh, en, rows in phases:
        lines += ['## ' + (en if english else zh), '']
        for first, last, w, h in rows:
            for i in range(first, last + 1):
                title, body, note = steps[i - 1][english]
                img = studio_image(i, leg=leg)
                width = 600 if w >= h else 480
                lines += [f'### {i:02d} · {title}', '', body, '',
                          f'<a href="{img}"><img src="{img}" width="{width}" alt="{escape(title)}" /></a>', '', note, '']
        if anchor == "imu-installation":
            lines += [f'<details><summary>{PLAIN[english]}</summary>', '']
            for step in STEPS:
                if step['group'] != 'plain':
                    continue
                title, body, note = step['en' if english else 'zh']
                if 'project_url' in step:
                    label = 'EasyEDA project' if english else '嘉立创 EDA 工程'
                    note += f' [{label}]({step["project_url"]})'
                    license_label = 'Personal non-commercial use' if english else '个人非商业复刻许可'
                    note += f' · [{license_label}]({step["personal_use_license_url"]})'
                img = step['image'].removeprefix('../')
                lines += [f'**{title}**', '', body, '', f'<a href="{img}"><img src="{img}" width="460" alt="{escape(title)}" /></a>', '', note, '']
            lines += ['</details>', '']
    return lines


STEPS = [
    {
        "slug": "banana-battery-front-white", "group": "plain", "image": "../assets/boards/banana-battery-front-white.jpg",
        "project_url": "https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2",
        "personal_use_license_url": "https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/LICENSE",
        "zh": ("普通取电板与电池触点", "普通版用第 8 盘原版左右壳，省略键帽。把取电板装在电池仓顶部，双插针对准 NP-F550 触点。图示为装好后的状态。", "普通香蕉板由群友小鹏造旗舰原创。"),
        "en": ("Fit the banana board to the battery contacts", "Use both original shells from plate 8 and omit the button. Align the two pins at the top of the cradle with the NP-F550 contacts. The photo shows the final fit.", "Original design by community member 小鹏造旗舰. Thank you for generously sharing it."),
    },
    {
        "slug": "banana-battery-rear-white", "group": "plain", "landscape": True, "image": "../assets/boards/banana-battery-rear-white.jpg",
        "zh": ("接好电源线，沿背板收纳余线", "用配套 AMP2.0 电源线接入 HUB V3 的 CN1。1 脚留空，2 脚接 VIN，3 脚接 GND。", "按丝印核对极性，余线避开电池卡扣和舵机活动区。"),
        "en": ("Connect power and tuck cables along the backplate", "Plug the matching AMP2.0 power lead into HUB V3 CN1. Leave pin 1 open, connect VIN to pin 2 and GND to pin 3.", "Check polarity against the markings. Keep the cable clear of the battery latch and joints."),
    },
    {
        "slug": "head-servo-bracket", "anchor": "head-servo-bracket", "group": "neck",
        "image": "../assets/body-assembly/head-servo-bracket-studio.webp", "size": (1086, 1448),
        "zh": ("装好支架两侧的轴承", "把白色支架的两个长方孔上下排齐，大圆孔朝右。将两只轴承分别装到图中支架的上、下两侧。", "从侧面看，两只轴承都应贴平，不能一边高、一边低。"),
        "en": ("Fit both bracket bearings", "Hold the white bracket with the two rectangular openings one above the other and the large round hole on the right. Fit one bearing at the top and one at the bottom as shown.", "Check from the side that both bearings sit flat without tilting."),
    },
    {
        "slug": "head-servo-alignment", "anchor": "head-servo-alignment", "group": "neck",
        "image": "../assets/body-assembly/head-servo-alignment-studio.webp", "size": (1086, 1448),
        "zh": ("对准头部舵机的输出轴", "保持支架方向不变。把舵机放在支架上方，标签朝向自己，输出轴对准上侧轴承。", "核对方向时看白色插座。它应朝图的上方，远离支架。"),
        "en": ("Align the head servo shaft", "Keep the bracket in the same position. Place the servo above it with the label facing you. Align the output shaft with the upper bearing.", "The white socket should face the top of the image, away from the bracket."),
    },
    {
        "slug": "head-servo-cables", "anchor": "head-servo-cables", "group": "neck",
        "image": "../assets/body-assembly/head-servo-cables-studio.webp", "size": (1086, 1448),
        "zh": ("固定支架，接好两根线", "将另一颗舵机的两个插座对准支架背面的长方孔。固定中间和四角的螺丝，再从两个窗口各插入一根三芯线。", "上面的线向左弯，下面的线向下绕回。两个白色插头都留在外面，方便下一步接线。"),
        "en": ("Secure the bracket and connect both leads", "Align the second servo’s sockets with the two rectangular openings from behind. Tighten the centre screw and the four corner screws. Plug one three-wire lead into each socket through its opening.", "Curve the upper lead to the left and loop the lower one down and back up. Keep both white plugs free for the next step."),
    },
    {
        "slug": "head-lower-shell", "anchor": "head-lower-shell", "group": "neck",
        "image": "../assets/body-assembly/head-lower-shell-studio.webp", "size": (1086, 1448),
        "zh": ("把舵机组件放入头盖下壳", "将橙色下壳的圆弧端朝上、散热槽朝下。把舵机组件放入壳内，白色转轴在左，黑色舵机轴在右。", "对齐白色支架的固定孔，先把三个插头引到壳外，别让线束压在支架下面。"),
        "en": ("Seat the servos in the lower head shell", "Orient the orange shell with its rounded end at the top and the vents at the bottom. Seat the assembly with the white pivot on the left and the black servo shaft on the right.", "Line up the mounting holes in the white bracket. Keep all three plugs outside the shell and the wires clear of the bracket base."),
    },
    {
        "slug": "beak-bearing", "anchor": "beak-bearing", "group": "neck",
        "image": "../assets/body-assembly/beak-bearing-studio.webp", "size": (1254, 1254),
        "zh": ("给鸭嘴装上轴承", "将鸭嘴内侧朝向自己，U 形开口朝上。对准左侧耳片内侧的圆槽，将轴承压平。", "检查轴承是否贴合槽底。右侧耳片留给舵机轴，不装轴承。"),
        "en": ("Fit the beak bearing", "Face the inside of the beak towards you with the U-shaped opening at the top. Press one bearing squarely into the recess on the inside of the left tab.", "Check that the bearing sits flat in its recess. Leave the right tab free for the servo shaft."),
    },
    {
        "slug": "beak-installed", "anchor": "beak-installed", "group": "neck",
        "image": "../assets/body-assembly/beak-installed-studio.webp", "size": (1086, 1448),
        "zh": ("装上鸭嘴，检查开合", "把左侧轴承对准白色转轴，右侧耳片对准黑色舵机轴。装好鸭嘴后，固定白色支架，将下方的线从壳边引出。", "保持断电，轻轻开合鸭嘴，确认两侧转动顺畅，线束没有夹在转轴或壳边。"),
        "en": ("Attach the beak and check its travel", "Align the left bearing with the white pivot and the right tab with the black servo shaft. Fit the beak, secure the white bracket and bring the lower lead out past the shell edge.", "With power off, gently open and close the beak. Check that both sides move freely and that neither pivot nor the shell edge pinches a wire."),
    },
    {
        "slug": "05-head-neck", "group": "neck",
        "zh": ("连接头部与颈部，预留线束活动量", "将头壳与白色颈部支架连接，核对连接件、轴承和螺丝位置。黑色总线线束从支架侧面引出，给转头和俯仰保留自然弯曲的余量。", "不要把余线夹在头壳开口与支架之间。本图为头颈连接参考，颈部总成仍需继续与躯干连接。"),
        "en": ("Connect the head and neck, leaving cable slack", "Join the head shell to the white neck bracket, checking the bracket, bearing and fastener positions. Route the black bus harness along the side with a relaxed bend for head rotation and pitch movement.", "Do not trap spare cable between the head-shell opening and the bracket. This photo shows the head/neck connection; the neck assembly must still be joined to the torso."),
    },
    {
        "slug": "neck-board", "anchor": "neck-board", "group": "neck",
        "project_url": "https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2",
        "image": "../assets/body-assembly/neck-board-wiring-studio.webp",
        "zh": ("鸭脖集成板接线", "将集成板固定在两只颈部舵机背面。把通往头部的线束接到上方插座，通往躯干的线束接到下方插座。", "从侧面看，两束线分别向上、向下自然弯曲。"),
        "en": ("Connect the neck board", "Mount the board behind the two neck servos. Plug the head cable into the upper socket and the torso cable into the lower one.", "From the side, one cable should curve up and the other down."),
    },
    {
        "slug": "neck-board-connectors", "anchor": "neck-board-connectors", "group": "neck",
        "image": "../assets/body-assembly/neck-board-connectors-studio.webp",
        "zh": ("从斜侧检查插头", "从斜侧看板边的两个白色插头，确认上下插头都已插到底，没有歪斜。", "检查板边和白色支架之间有没有夹住线。"),
        "en": ("Check both plugs at an angle", "Look along the edge of the board at an angle. Check that both white plugs sit straight and are fully seated.", "Make sure no wire is pinched between the board and the white bracket."),
    },
    {
        "slug": "neck-board-rear", "anchor": "neck-board-rear", "group": "neck",
        "image": "../assets/body-assembly/neck-board-rear-studio.webp",
        "zh": ("核对板背四颗螺丝", "从背面看黑色集成板，左右各有两颗固定螺丝。确认四颗螺丝都已装好，板面贴平。", "保持断电，轻轻左右转头，再试着抬头和低头，确认线束不会绷紧或被夹住。"),
        "en": ("Check the rear mounting screws", "Check the back of the black board. It should sit flat, with two mounting screws on each side, four in total.", "With power off, gently turn and tilt the head. Check that the cables stay slack and clear of the joints."),
    },
]

GROUPS = {
    "neck": (
        "neck-photos",
        bilingual("头颈连接与线束预留", "Head and neck assembly and cable routing"),
        bilingual("先断电。装好头部舵机组件，再把组件放入头盖下壳，装上鸭嘴，最后连接颈部。方向以各步配图为准。", "Disconnect power. Assemble the head servos, seat them in the lower shell, then fit the beak and connect the neck. Directions refer to the image in each step."),
        bilingual("头盖下壳 · 鸭嘴 · 颈部", "Lower shell · Beak · Neck"),
    ),
}


def render_photo_group(group):
    if group == "legs":
        return render_legs()
    if group == "body":
        return render_torso()
    if group == "neck":
        return "<!-- neck-guide:start -->" + render_neck() + "<!-- neck-guide:end -->"
    raise KeyError(group)


def render_neck():
    identifier, title, intro, badge = GROUPS["neck"]
    selected = [s for s in STEPS if s["group"] == "neck"]
    cards = []
    for number, step in enumerate(selected, 1):
        alt = escape(step["zh"][0], quote=True)
        heading, body, detail = [bilingual(*pair) for pair in zip(step["zh"], step["en"])]
        if step.get("project_url"):
            url = escape(step["project_url"], quote=True)
            detail += f' <a href="{url}" data-en="EasyEDA Pro project">嘉立创 EDA 工程</a>'
        if step.get("personal_use_license_url"):
            url = escape(step["personal_use_license_url"], quote=True)
            detail += f' · <a href="{url}" data-en="Personal non-commercial use">个人非商业复刻许可</a>'
        image = step.get("image", "../assets/body-assembly/" + step["slug"] + ".jpg")
        frame = ' style="aspect-ratio:3/4"' if step["slug"] == "beak-bearing" else ""
        landscape = " body-step--landscape" if step.get("landscape") else ""
        width, height = step.get("size", (1448, 1086) if step.get("landscape") else (1086, 1448))
        anchor = f' id="{escape(step["anchor"], quote=True)}"' if "anchor" in step else ""
        cards.append(
            f'<article{anchor} class="head-step{landscape}">'
            f'<a class="head-step__photo" href="{image}" target="_blank" rel="noopener" aria-label="放大查看：{alt}">'
            f'<img src="{image}" alt="{alt}" width="{width}" height="{height}"{frame} loading="lazy" decoding="async"></a>'
            f'<div class="head-step__copy"><h4><span class="head-step__number">{number:02d}</span>{heading}</h4>'
            f'<p>{body}</p><p class="head-step__detail">{detail}</p>'
            '</div></article>'
        )
    # Group the servo assembly, shell and beak fitting, and neck checks in separate rows.
    rows = ''.join(
        f'<div class="head-photo-grid torso-row-{len(row)}">{"".join(row)}</div>'
        for row in (cards[:3], cards[3:6], cards[6:]) if row
    )
    return (
        '<div class="torso-guide">'
        f'<section class="head-photos body-photos" id="{identifier}" aria-labelledby="{identifier}-title">'
        '<div class="head-photos__heading"><div><p class="eyebrow">ASSEMBLY / PHOTO REFERENCE</p>'
        f'<h3 id="{identifier}-title">{title}</h3></div><span class="badge">{badge}</span></div>'
        f'<p class="head-photos__intro">{intro}</p>{rows}'
        '<p class="head-photos__more"><a href="https://github.com/kissqy/Microduck-kissqy/blob/main/docs/BODY-ASSEMBLY.md" data-en="Full illustrated torso, leg and neck guide ↗">查看躯干、双腿与头颈完整图解 ↗</a></p></section></div>'
    )


def render_markdown(language):
    english = language == "en"
    lines = [
        '[简体中文](BODY-ASSEMBLY.md) | **English** | [Русский](BODY-ASSEMBLY.ru.md)' if english else '**简体中文** | [English](BODY-ASSEMBLY.en.md) | [Русский](BODY-ASSEMBLY.ru.md)', '',
        '# Torso, legs and head/neck connections · illustrated guide' if english else '# 躯干、双腿与头颈连接 · 装配图解', '',
        ('[Legs](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#leg-photos) · [Torso](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#body-photos) · [Join the legs](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#leg-join) · [Inside the head](HEAD-ASSEMBLY.en.md) · [3D reference](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#assembly-3d)' if english else '[双腿装配](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#leg-photos) · [躯干装配](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#body-photos) · [双腿合装](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#leg-join) · [头部内部安装五步图解](HEAD-ASSEMBLY.md) · [3D 装配参考](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#assembly-3d)'), '',
    ]
    lines += phase_markdown(english, LEG_PHASES, LEG_INTRO, leg=True)
    lines += roller_markdown(english)
    lines += phase_markdown(english, PHASES, INTRO)
    lines += phase_markdown(english, JOIN_PHASES, JOIN_INTRO, leg=True)
    for step in STEPS:
        if step["group"] == "plain":
            continue
        title, body, detail = step[language]
        if step.get("project_url"):
            label = "EasyEDA Pro project" if english else "嘉立创 EDA 工程"
            detail += f' [{label}]({step["project_url"]})'
        if step.get("personal_use_license_url"):
            label = "Personal non-commercial use" if english else "个人非商业复刻许可"
            detail += f' · [{label}]({step["personal_use_license_url"]})'
        image = step['image'].removeprefix('../') if step.get('image') else 'assets/body-assembly/' + step['slug'] + '.jpg'
        width = 680 if step.get('landscape') else 480
        lines += [f'## {title}', '', body, '', f'<a href="{image}"><img src="{image}" width="{width}" alt="{escape(title, quote=True)}" /></a>', '', detail, '']
    if english:
        lines += ['## Match the branch connections', '', '| Branch | Connection reference |', '| --- | --- |', '| Head/neck | HAT → 34 → 33 → 32 → 31 → 30 → HUB |', '| Right leg | HUB → 10 → 11 → 12 → 13 → 14 |', '| Left leg | HUB → 20 → 21 → 22 → 23 → 24 |', '| IMU | HUB → IMU bus connector J1 |', '', 'The four HUB bus ports share their nets. Port-to-branch positions in a photo are not mandatory. With an all-black harness, check GND, power and DATA by connector signals rather than wire color.', '', '[HUB hardware and power connections](../hardware/README.en.md) · [Full build guide](MICRODUCK-BUILD-GUIDE.en.md)']
    else:
        lines += ['## 对照支路连接关系', '', '| 支路 | 连接参考 |', '| --- | --- |', '| 头颈 | HAT → 34 → 33 → 32 → 31 → 30 → HUB |', '| 右腿 | HUB → 10 → 11 → 12 → 13 → 14 |', '| 左腿 | HUB → 20 → 21 → 22 → 23 → 24 |', '| IMU | HUB → IMU 总线端子 J1 |', '', 'HUB 四个总线口电气共网，不把照片中的端口位置规定为固定支路。全黑线束按 GND、电源、DATA 信号核对，不按线色判断。', '', '[HUB 硬件与取电说明](../hardware/README.md) · [返回复刻总教程](MICRODUCK-BUILD-GUIDE.md)']
    return '\n'.join(lines) + '\n'


if __name__ == '__main__':
    root = Path(__file__).resolve().parents[1]
    for language, filename in [('zh', 'BODY-ASSEMBLY.md'), ('en', 'BODY-ASSEMBLY.en.md')]:
        (root / 'docs' / filename).write_text(render_markdown(language))
    pages = {
        'assembly.html': [('leg-guide', render_legs), ('torso-guide', render_torso),
                          ('neck-guide', render_neck)],
        'roller.html': [('roller-guide', render_rollers)],
    }
    for filename, sections in pages.items():
        page = root / 'docs/build' / filename
        html = page.read_text()
        for name, render in sections:
            start, end = f'<!-- {name}:start -->', f'<!-- {name}:end -->'
            if html.count(start) != 1 or html.count(end) != 1:
                raise ValueError(f'Expected one {name} in {filename}')
            prefix, rest = html.split(start)
            _, suffix = rest.split(end)
            html = prefix + start + render() + end + suffix
        page.write_text(html)
    print('Rendered assembly and roller skate guides, including both assembly Markdown editions.')
