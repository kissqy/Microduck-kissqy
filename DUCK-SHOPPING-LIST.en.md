[简体中文](DUCK-SHOPPING-LIST.md) | **English** | [Русский](DUCK-SHOPPING-LIST.ru.md)

# 🦆 Microduck shopping guide

> [!WARNING]
> Only the **HAT, IMU and HUB** versions published in this repository are supported.
>
> No commercial organization has been authorized. For commercial use, [contact the author](https://github.com/kissqy/Microduck-kissqy/blob/main/docs/assets/purchase-wechat-qr.jpg) and follow the [license terms](https://github.com/kissqy/Microduck-kissqy/blob/main/LICENSE).

[🏠 Project homepage](README.en.md)

**Assembled-board reference subtotal: CNY 3228.06**, including the 32GB microSD card and card reader, before printing. Printing costs are additional, based on an actual quote or filament budget. This includes the HUB at CNY 69 and the standard banana power board at CNY 39. Additional cables and shipping are extra.

**Choose one power board.** The CNY 79 latching-switch version adds CNY 40 to either route, bringing the assembled-board total to **CNY 3268.06**.

**[Open the shopping checklist (Chinese) →](https://kissqy.github.io/Microduck-kissqy/build/shopping.html)** · [Compare budget totals (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/shopping.html)

The online pages show totals first, then specifications, quantities and purchase links. The tables below use the author's purchase references, filtered for the default assembled-board route. Normal use uses the released models and Robot Console.

## Complete parts at a glance

| 3D-printed parts | Hardware kit |
| :---: | :---: |
| [![Microduck 3D-printed head shells, faceplate, body and leg parts](docs/assets/microduck-3d-printed-parts.webp)](docs/assets/microduck-3d-printed-parts.webp) | [![Microduck gamepad, 15 servos, controller, boards, batteries, bearings, cables and fasteners](docs/assets/microduck-hardware-kit.webp)](docs/assets/microduck-hardware-kit.webp) |

Open either image for a full-size view.

## Total cost comparison

| Item | Buy assembled boards | DIY boards, including tools |
| --- | ---: | ---: |
| Duck body, including gamepad, foot covers, metal parts and spare stock | ¥2765.06 | ¥2765.06 |
| kissqy-made HAT + IMU | [HAT ¥119 + IMU ¥99](https://item.taobao.com/item.htm?id=1095121548583) | ¥94.22–134.22 · first component purchase |
| kissqy-made HUB (buffer capacitor included) | ¥69 | ¥69 |
| kissqy-made banana power board (AMP2.0) | ¥39 | ¥39 |
| kissqy-made neck integration board | ¥39 | ¥39 |
| kissqy-made ToF | ¥98 | ¥98 |
| Soldering / programming tools and consumables | No board-soldering tools; assembled IMU has FT6 preflashed | ¥800–1000 |
| **Total without a printer** | **¥3228.06** | **¥3904.28–4144.28** |
| 3D printer allowance | +¥3500 | +¥3500 |
| **Total including a printer** | **¥6728.06** | **¥7404.28–7644.28** |

Printing-service fees are quoted separately. The complete set includes both face variants and their head shells. [Printing guide and previews for all 11 plates](hardware/3d-print-frankenduck/README.en.md).

- **The base table excludes printed parts or filament; printing costs are additional, based on an actual quote or filament budget. Robot-assembly labor, a computer, additional cables, new-order shipping and losses are extra.** The body includes 15 HD1910 servos at ¥123 each; the microSD card and card reader are priced and included.
- HAT, IMU and HUB are listed separately in the board purchasing table below. The HUB includes the main-power buffer capacitor; no separate capacitor purchase is needed.
- DIY board materials use full component packs; the range covers free PCB coupons / no coupons. [Board cost breakdown](hardware/README.en.md#build-cost) · [Tool budget](docs/BUILD-TOOLS.en.md#budgeting-for-tools-from-scratch). Reuse existing tools; the assembled-board option assumes you have normal assembly hand tools.

The author supplied reference prices for the EAGET 32GB monitoring / dashcam microSD card (CNY 39.90) and one SAMZHE dual-head high-speed card reader, supporting simultaneous SD / TF card reading (CNY 22.90). Both are included in the body and whole-duck subtotals; 32GB is sufficient, and an existing card reader may be reused.

## Board purchasing details

| Board | Quantity | Reference unit price | Purchase |
| --- | ---: | --- | --- |
| kissqy-made HAT expansion board for ZERO 3W<br><sub><strong>AMP2.0 servo connectors</strong>; <strong>plug-in speaker</strong>; <strong>no manual jumpers</strong>; stable communication <strong>without packet loss</strong>.<br>Power, servo communication and audio connections for ZERO.</sub> | 1 | CNY 119 | [Select HAT](https://item.taobao.com/item.htm?id=1095121548583) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hat-installation) · [EDA project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_HAT_REVA_SCH_2026-10-15.epro2) |
| kissqy-made IMU orientation module<br><sub><strong>AMP2.0 interface</strong>; stable orientation <strong>without drift</strong>; <strong>FT6 preflashed</strong>.<br>Mount against the repository battery holder backplate with J1 pointing up to <strong>use the author&#x27;s IMU calibration</strong>.</sub> | 1 | CNY 99 | [Select IMU](https://item.taobao.com/item.htm?id=1095121548583) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#imu-installation) · [EDA project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_imu_to_dxl_RevA_V1_2026-11-13.epro2) |
| kissqy-made HUB V3 (buffer capacitor included)<br><sub>Servo and battery-power distribution; onboard <strong>1000 µF buffer capacitor</strong> <strong>helps prevent ZERO resets</strong> from transient supply dips.<br>Mount above servos 10 and 20; every V3 connector, including power, uses AMP2.0. Match wiring and polarity to the board markings.</sub> | 1 | CNY 69 | [Select HUB](https://item.taobao.com/item.htm?id=1095121548583) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hub-installation) · [EDA project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2) |
| kissqy-made AMP2.0 banana power board | 1 board | ¥39 | [Photos and wiring](hardware/BANANA-POWER.en.md) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#banana-installation) · [EDA project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) |
| kissqy-made banana power board with latching switch<br><sub>Press once for power and again to switch off without removing the battery. Choose this or the ¥39 standard board.</sub> | 1 board | ¥79 | [Buy on Taobao](https://item.taobao.com/item.htm?abbucket=0&id=1095121548583&skuId=6166031588750) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#switch-board) · [Switch demo and shell options](https://kissqy.github.io/Microduck-kissqy/build/face.html#banana-switch-demo) |
| kissqy-made neck integration board<br><sub>The board mounts behind the two neck servos and routes the cables out to the side, reducing the chance of pinching a wire as the head turns or tilts.</sub> | 1 board | ¥39 | [Select neck integration board](https://item.taobao.com/item.htm?id=1095121548583) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#neck-board) · [R6 EDA project](hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2) |
| kissqy-made ToF · 8×8 laser ranging module<br><sub><strong>Plug and play. No soldering required.</strong> Connect the included four-wire cable to HAT J5.<br>Includes a VL53L5CX module and an optical lens cover. The M4 face board already includes ToF.</sub> | 1 kit | ¥98.00 | [Buy](https://item.taobao.com/item.htm?abbucket=0&id=1095121548583&skuId=6168755065356) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?lang=en#head-photos) |
| kissqy-made M4 integrated LED face board<br><sub>The <strong>seven-color fill light</strong> has adjustable brightness. Status LEDs show battery level, connectivity, controller status and video transmission.<br>A <strong>forward-facing ToF sensor</strong> and <strong>head IMU</strong> share one board. The included four-pin cable plugs into the existing HAT.</sub> | 1 board | ¥198 | [Select the M4 LED face board](https://item.taobao.com/item.htm?id=1095121548583) · [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?lang=en#face-m4-install) · [Board guide](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=en#board) |

### Foot covers and metal parts

The first three items total CNY 124.40 in the base budget. Quick-change roller skates are optional and priced separately.

| Accessory | Quantity | Reference price | Benefits | Shop |
| --- | ---: | ---: | --- | --- |
| **Microduck TPU anti-slip foot covers** | 1 set | CNY 59.00 per set | Flexible TPU improves grip when starting and turning on smooth floors such as tile or wood, while protecting both the feet and the floor. | [Buy on Taobao](https://e.tb.cn/h.ju7w8NgGzfHxz0u?tk=LGjO6lq26JF) |
| **Metal kit (body brackets)** | 1 set | CNY 12.90 per set | Rigid brackets reinforce the body-to-leg connections and reduce flex under load. | [Buy on Taobao](https://e.tb.cn/h.ju7CMdCOGPzMhZ2?tk=RqXP6lqWAn8) |
| **Metal servo horn** | 15 | CNY 3.50 each, CNY 52.50 total | Transfers torque from the servo shaft to the joint. | [Buy on Taobao](https://item.taobao.com/item.htm?id=1099891150825&skuId=6323184222733) |
| **Quick-change roller skates** (optional) | 1 set | CNY 96.00 per set | Switch between flat soles and skates without removing the ankle servos or orange upper mounts. [Installation guide](https://kissqy.github.io/Microduck-kissqy/build/roller.html?lang=en) | [Buy on Taobao](https://item.taobao.com/item.htm?id=1112088440422&skuId=6336705006285) |

### Battery power connection

**Every HUB V3 connector uses AMP2.0, including its power input; the banana power board also uses AMP2.0.** With assembled HAT / IMU / HUB V3 boards, matching pre-made cables and the banana power board, board and power-harness connections plug together without soldering. The standard board without a switch is ¥39, with a right-angle AMP2.0 connector. [HUB V3 schematic and PCB](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2).

The repository provides only the **all-AMP2.0 HUB V3 project**. Connect the battery through the banana power board and matching AMP2.0 cable to CN1: **pin 1 unconnected, pin 2 VIN (+), pin 3 GND (−)**. Use the matching power and bus cables and follow the board markings. [HUB V3 schematic and PCB](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2).

## Duck body

**For Feetech HD1910 servos, order one kit of 20 extra-flexible silicone cables with 3-pin AMP2.0 connectors facing opposite directions (24 AWG).** Choose ready-made adapter cables to match the connectors on your HAT or IMU for peripheral modules. [Board connector guide](hardware/AMP2.0-VERSION.en.md)

### 🦆 Controller, servos and external modules

| Item / exact variant | Unit | Reference quantity | Subtotal | Shop / link |
| --- | --- | ---: | ---: | --- |
| **飞特 HD1910 串口总线舵机**<br>HD-1910-C001；HD-1910-C001<br>[Feetech guest blogger certificate](docs/assets/feetech-kissqy-certificate.webp) | 只 | 15 | ¥1845.00 | Author’s Taobao listing<br>[Purchase](https://e.tb.cn/h.jhmwoGCAcQbwZRt?tk=i4416azfdRS) |
| **Radxa ZERO 3W**<br>**1GB RAM**; no eMMC, with header pins | 个 | 1 | ¥359.00 | Author’s Taobao listing<br>[Product](https://item.taobao.com/item.htm?ft=t&id=1095121548583&skuId=6171971129812) |
| **EAGET 32GB microSD / TF card**<br>Monitoring / dashcam variant; 32GB is sufficient; reference price supplied by the author | card | 1 | ¥39.90 | JD.com<br>[Product](https://item.jd.com/7363306.html) |
| **SAMZHE dual-head high-speed card reader**<br>Simultaneous SD / TF card reading; reference price supplied by the author; reuse one you already have | unit | 1 | ¥22.90 | JD.com<br>[Product](https://3.cn/393kj-8k?jkl=@I2cIJ7xKJzv@) |
| **NP-F550 电池与双充套装**<br>【NP-F550补光灯专用▲2200mAh】2电+标准双充套裝；沣标 NP-F550 / 2200mAh / 2块电池＋标准双充 | 套 | 1 | ¥84.59 | fb数码旗舰店<br>[Product](https://item.taobao.com/item.htm?id=585415365001) |
| **IMX219 160° camera**<br>SKU: **IMX219 160度摄像头** | 个 | 1 | ¥64.35 | 树莓派零售商<br>[Product](https://item.taobao.com/item.htm?id=1083291197130&skuId=6300750750661) |
| **扬声器**<br>3525腔体-4Ω3W/喇叭；3525 腔体 / 4Ω 3W | 个 | 1 | ¥3.08 | 深圳市优信电子科技有限公司<br>[Product](https://item.taobao.com/item.htm?id=683920556900) |
| **GameSir 启明星2 wireless gamepad**<br>盖世小鸡启明星2；Bluetooth / Xbox mode | 个 | 1 | ¥89.91 | Taobao<br>[Product](https://e.tb.cn/h.j3ZcczhbdezbYBk?tk=1u6dTxTGFkS) |

### ⚙️ Bearings

| Item / exact variant | Unit | Reference quantity | Subtotal | Shop / link |
| --- | --- | ---: | ---: | --- |
| **6700 开式薄壁轴承**<br>6700开式【轴承钢·精品级】10\*15\*3MM；6700开式 / 10×15×3mm / 轴承钢精品级 | 只 | 5 | ¥9.70 | 优可吉轴承销售店<br>[Product](https://item.taobao.com/item.htm?id=625390659071) |
| **ET2216 薄壁轴承**<br>ET2216【精品级】16\*22\*4MM[轴承钢]；ET2216 / 16×22×4mm / 轴承钢精品级 | 只 | 12 | ¥34.92 | 优可吉轴承销售店<br>[Product](https://item.taobao.com/item.htm?id=733598659967) |
| **623ZZ miniature bearing**<br>Exact variant: **623 内3外10厚4**; optional for FrankenDuck rollers; **excluded from the base total** | pcs | 8 | ¥12.00 | EVT进口轴承<br>[Product](https://item.taobao.com/item.htm?id=618009195719) |

623ZZ reference: author's October 14, 2026 order; shipping ¥0.50, paid total ¥12.50. Assembly quantities depend on the roller setup. [Matching printing set](hardware/3d-print-frankenduck/README.en.md).

### 🔩 Screws

| Item / exact variant | Unit | Reference quantity | Subtotal | Shop / link |
| --- | --- | ---: | ---: | --- |
| **M2×4 十字盘头平尾自攻螺丝**<br>M2\*4[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×4 | 包（200个） | 1 | ¥3.03 | 固万基官方旗舰店<br>[Product](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×5 十字盘头平尾自攻螺丝**<br>M2\*5[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×5 | 包（200个） | 1 | ¥0.00 | 固万基官方旗舰店<br>[Product](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×6 十字盘头平尾自攻螺丝**<br>M2\*6[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×6 | 包（200个） | 1 | ¥3.31 | 固万基官方旗舰店<br>[Product](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×8 十字盘头平尾自攻螺丝**<br>M2\*8[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×8 | 包（200个） | 1 | ¥3.59 | 固万基官方旗舰店<br>[Product](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×8 超薄平尾自攻螺丝**<br>HUB 板专用；超薄头防卡鸭脖；200 个包邮 | 包（200个） | 1 | ¥1.91 | 天猫<br>[Product](https://detail.tmall.com/item.htm?id=619742150926&skuId=5593142362558) |
| **M2×20 十字盘头平尾自攻螺丝**<br>铁镀镍 / 十字圆头 / 平尾自攻 / M2×20 | 包（200个） | 1 | ¥3.88 (budget) | 固万基官方旗舰店<br>[Product](https://item.taobao.com/item.htm?id=534923831046) |
| **M2.6×8 十字盘头平尾自攻螺丝**<br>M2.6\*8[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2.6×8 | 包（200个） | 1 | ¥3.59 | 固万基官方旗舰店<br>[Product](https://item.taobao.com/item.htm?id=534923831046) |
| **M2.6×12 screws** (optional)<br>**For the skate frames only.** Select M2.6×12 in the listing. | pack of 200 | 1 | ¥3.20 | 固万基官方旗舰店<br>[Product](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×5 machine screws for metal servo horns**<br>Choose the length for the mounting position. Priced separately. | pack (200 screws) | 1 | ¥1.16 | [Buy, select M2×5](https://detail.tmall.com/item.htm?id=16908083014&skuId=5505364984903) |
| **M2×6 machine screws for metal servo horns**<br>Choose the length for the mounting position. Priced separately. | pack (200 screws) | 1 | ¥1.49 | [Buy, select M2×6](https://detail.tmall.com/item.htm?id=16908083014&skuId=5505364984903) |

### 🔌 Wiring and connectors

| Item / exact variant | Unit | Reference quantity | Subtotal | Shop / link |
| --- | --- | ---: | ---: | --- |
| **AMP2.0 extra-flexible silicone servo cable kit**<br>3P · 24 AWG · Connectors face opposite directions<br>20 cables per kit: 15 × 100 mm, 3 × 150 mm and 2 × 50 mm. | kit | 1 | ¥68.00 | [Buy on Taobao](https://item.taobao.com/item.htm?id=1108248039996&spm=a213gs.v2success.0.0.67cf48318oNhwf&skuId=6171419308944) |

NP-F550 is the original 2200mAh kit with two batteries and a standard dual charger. The M2×5 screws had a historical ¥0 promotional amount; this is not a regular selling price.

<details>
<summary>Reference purchase quantities and assembly notes</summary>

- **飞特 HD1910 串口总线舵机**：作者两次订单分别购入13只和2只，共15只；选择 HD-1910-C001 款式。
- **Radxa ZERO 3W**：已完成订单的主板款式；属于配套主控，不计入 HAT 86 个器件。
- **NP-F550 电池与双充套装**：按“NP-F550补光灯专用▲2200mAh，2电+标准双充套裝”原款式购买。
- **IMX219 160° camera**: buy from **树莓派零售商**, selecting the exact SKU **IMX219 160度摄像头** (SKU ID `6300750750661`). Reference unit price: **¥64.35**, included in the totals above; check the product page at checkout for the final price.
- **kissqy-made ToF** — Use the supplied four-wire cable to connect J1 on the ToF module to J5 on the HAT. No separate cable or soldering is needed.
- **Speaker / 扬声器**: choose the 3525 enclosure / 4Ω 3W variant. Match its connector to the assembled HAT and use a matching ready-made cable or adapter cable.
- **GameSir 启明星2 wireless gamepad**: one unit at the author's reference price of **¥89.91**, included in the duck body subtotal and whole-duck totals. Select the listed model; color and bundle are subject to the product page.
- **6700 开式薄壁轴承**：按订单参考采购数量计入，包含备料；尺寸顺序为内径×外径×宽度；两次订单为3只和2只。
- **ET2216 薄壁轴承**：按订单参考采购数量计入，包含备料；尺寸顺序为内径×外径×宽度；两次订单为10只和2只。
- **M2×4 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- **M2×5 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。原订单商品金额为0元（订单优惠），不代表常规售价。
- **M2×6 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- **M2×8 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- **M2×20 十字盘头平尾自攻螺丝**：Budget for one pack of 200. The CNY 3.88 estimate carries over from the previous list. Check the listed price for M2×20.
- **M2.6×8 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- The body and full robot totals include one ¥68 servo cable kit. All three lengths come in the same kit.

</details>

**[Buy complete robot parts (Taobao)](https://e.tb.cn/h.jhmwoGCAcQbwZRt?tk=i4416azfdRS)**

## PCB

Component lists and reference designators:

| Board | Original detailed list | Fabrication record |
| --- | --- | --- |
| **kissqy-made HAT** · HAT-V5 | [86 components](hardware/README.en.md#full-reference-designator-boms) | [HAT](hardware/HAT-TIMELINE.en.md) |
| **kissqy-made IMU** · IMU-TO-DLX-V2 | [25 components](hardware/README.en.md#full-reference-designator-boms) | [IMU](hardware/IMU-TIMELINE.en.md) |

**[🔧 Open PCB procurement and board costs](hardware/README.en.md#shopping-list)**

## Tools

**🧰 Keep build tools and consumables in their own list.** It includes solder paste, tweezers, stencils, hotplate, soldering stations, solder wick, cleaning supplies and programming/debugging tools. Reuse tools you already have; these purchases are outside the duck hardware total.

**[🧰 Open the tools and consumables list](docs/BUILD-TOOLS.en.md)**

[📊 Excel snapshot (2026-10-13, Chinese; use the online lists for current purchases)](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/Microduck-HAT-IMU-Shopping-List-20261013.xlsx)


