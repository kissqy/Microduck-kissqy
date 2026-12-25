**简体中文** | [English](DUCK-SHOPPING-LIST.en.md) | [Русский](DUCK-SHOPPING-LIST.ru.md)

# 🦆 Microduck 鸭子采购总清单

> [!WARNING]
> 仅适配本仓库开源版本的 **HAT、IMU、HUB**。
>
> 本仓库未授权任何商业组织。商业使用请[联系作者](https://github.com/kissqy/Microduck-kissqy/blob/main/docs/assets/purchase-wechat-qr.jpg)，并遵守[分项许可](https://github.com/kissqy/Microduck-kissqy/blob/main/LICENSE)。

[🏠 返回项目首页](README.md)

**成品板路线已列价参考合计：¥3228.06**，已含 32GB TF 卡与读卡器；打印费用按实际报价或耗材预算另计。已含 HUB ¥69 和普通香蕉取电板 ¥39，额外线束与运费另计。

**香蕉板二选一。** 选用 ¥79 自锁开关香蕉板时，两种路线均加 ¥40，成品板路线合计 **¥3268.06**。

**[打开可勾选的在线采购清单 →](https://kissqy.github.io/Microduck-kissqy/build/shopping.html)** · [先看各方案预算与明细](https://kissqy.github.io/Microduck-kissqy/build/shopping.html)

在线页面先给金额，再给规格、数量和购买入口；下面是按成品板默认路线整理的参考采购明细。日常操作使用配套现成模型和机器人中控。

## 整机零件一览

| 3D 打印件 | 整机零件包 |
| :---: | :---: |
| [![Microduck 头壳、脸板、机身和腿部等 3D 打印件平铺图](docs/assets/microduck-3d-printed-parts.webp)](docs/assets/microduck-3d-printed-parts.webp) | [![Microduck 手柄、15 个舵机、主控与板卡、电池、轴承、线束和紧固件平铺图](docs/assets/microduck-hardware-kit.webp)](docs/assets/microduck-hardware-kit.webp) |

点图放大查看。

## 总价对比

| 项目 | 购买成品板 | 自己手焊（含工具） |
| --- | ---: | ---: |
| 鸭子本体（含手柄、脚套、金属件与参考备料） | ¥2765.06 | ¥2765.06 |
| kissqy自制 HAT＋IMU | [HAT ¥119＋IMU ¥99](https://item.taobao.com/item.htm?id=1095121548583) | ¥94.22～134.22 · 首批材料 |
| kissqy自制 HUB 成品分线板（含缓冲电容） | ¥69 | ¥69 |
| kissqy自制 香蕉取电板（AMP2.0） | ¥39 | ¥39 |
| kissqy自制 鸭脖集成板 | ¥39 | ¥39 |
| kissqy自制 ToF | ¥98 | ¥98 |
| 焊接、烧录工具与耗材 | 无需焊板工具；成品 IMU 已烧录 FT6 | ¥800～1000 |
| **不买打印机合计** | **¥3228.06** | **¥3904.28～4144.28** |
| 3D 打印机预算 | ＋¥3500 | ＋¥3500 |
| **含打印机合计** | **¥6728.06** | **¥7404.28～7644.28** |

代打费用按实际报价另计。整机、带灯鸭脸和普通鸭脸共用一份打印包，按板型和开关选件即可。[查看优化说明与 11 盘选件](hardware/3d-print-frankenduck/README.md)。

- **上表基础合计尚未计入打印件或打印耗材，按实际报价或耗材预算另计。整机装配人工、电脑、额外线束等项目，以及运费与损耗另计。** 本体已含15只 HD1910 舵机，单价 ¥123；TF 卡与读卡器已列价计入。
- HAT、IMU、HUB 在下方板卡采购表分别列出；HUB ¥69 已带总电源缓冲电容，用于缓冲舵机瞬时负载，防止瞬时压降导致 ZERO 重启，无需单独购买电容。
- 手焊材料按首次整包采购，区间对应 PCB 有券／无券；[板卡成本](hardware/README.md#制作成本) · [工具预算](docs/BUILD-TOOLS.md#从零配工具预算)。已有工具可复用，成品板方案的常规组装手工具自备。

## 板卡采购明细

| 板卡 | 数量 | 参考单价 | 购买入口 |
| --- | ---: | --- | --- |
| kissqy自制 HAT ZERO3W主控扩展板<br><sub><strong>AMP2.0 舵机接口</strong>；<strong>喇叭直插即用</strong>，<strong>无需自行短接</strong>；通信稳定<strong>不丢包</strong>。<br>配套 ZERO 使用，提供供电、舵机通信与音频连接。</sub> | 1 块 | ¥119 | [选择 HAT 款式](https://item.taobao.com/item.htm?id=1095121548583) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hat-installation) · [EDA 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_HAT_REVA_SCH_2026-10-15.epro2) |
| kissqy自制 IMU姿态模块<br><sub><strong>AMP2.0 接口</strong>；姿态稳定<strong>不漂移</strong>；<strong>已预烧录 FT6</strong>，无需另行烧录。<br>配套仓库电池仓，贴合背部主安装板、J1 端子朝上固定，可<strong>直接使用作者 IMU 标定参数</strong>。</sub> | 1 块 | ¥99 | [选择 IMU 款式](https://item.taobao.com/item.htm?id=1095121548583) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#imu-installation) · [EDA 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_imu_to_dxl_RevA_V1_2026-11-13.epro2) |
| kissqy自制 HUB V3 成品分线板（含缓冲电容）<br><sub>舵机总线与电池供电分线；板载 <strong>1000 µF 缓冲电容</strong>，<strong>防止瞬时压降导致 ZERO 重启</strong>。<br>安装在 10、20 舵机上方；V3 所有接口（含电源输入）均为 AMP2.0，按实板丝印核对接线和极性。</sub> | 1 块 | ¥69 | [选择 HUB 款式](https://item.taobao.com/item.htm?id=1095121548583) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hub-installation) · [EDA 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2) |
| kissqy自制 AMP2.0 香蕉取电板 | 1 块 | ¥39 | [安装与接线](hardware/BANANA-POWER.md) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#banana-installation) · [EDA 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) |
| kissqy自制 自锁开关香蕉板<br><sub>电池留在仓内，按一下开机，再按一下断电。与 ¥39 普通款二选一。</sub> | 1 块 | ¥79 | [淘宝购买](https://item.taobao.com/item.htm?abbucket=0&id=1095121548583&skuId=6166031588750) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#switch-board) · [开关演示与左壳选件](https://kissqy.github.io/Microduck-kissqy/build/face.html#banana-switch-demo) |
| kissqy自制 鸭脖集成板<br><sub>板卡固定在两只颈部舵机背面，线束从侧面集中引出，转头、抬头时不易夹线。</sub> | 1 块 | ¥39 | [选择鸭脖集成板款式](https://item.taobao.com/item.htm?id=1095121548583) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#neck-board) · [R6 工程](hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2) |
| kissqy自制 ToF · 8×8 激光测距模块<br><sub><strong>直插 HAT J5，免焊接，即插即用。</strong><br>采用 VL53L5CX，随附四芯连接线和光学镜头盖。M4 鸭脸集成板已含 ToF，无需另购。</sub> | 1 套 | ¥98.00 | [购买](https://item.taobao.com/item.htm?abbucket=0&id=1095121548583&skuId=6168755065356) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) |
| kissqy自制 LED 鸭脸集成板 M4<br><sub><strong>七色补光</strong>可调亮度，状态灯显示电量、联网、主控和视频传输。<br><strong>前向 ToF 测距</strong>与<strong>头部 IMU</strong>集成在同一块板上，随板 4P 线直连原有 HAT。</sub> | 1 块 | ¥198 | [选择 LED 鸭脸集成板 M4 款式](https://item.taobao.com/item.htm?id=1095121548583) · [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install) · [板卡专题](https://kissqy.github.io/Microduck-kissqy/build/face.html#board) |

### 脚套与金属件

前三项合计 ¥124.40，计入基础采购。易拆装滑轮鞋为选配，费用另计。

| 配件 | 数量 | 参考价 | 优势 | 购买链接 |
| --- | ---: | ---: | --- | --- |
| **鸭鸭 TPU 防滑脚套** | 1 套 | ¥59.00／套 | 柔性 TPU 增加脚底抓地力，减少在瓷砖、木地板等光滑地面起步和转向时打滑，同时保护脚掌和地板。 | [淘宝购买](https://e.tb.cn/h.ju7w8NgGzfHxz0u?tk=LGjO6lq26JF) |
| **金属套件（机身支架）** | 1 套 | ¥12.90／套 | 为机身与腿部的连接提供刚性支撑，减小受力时的变形。 | [淘宝购买](https://e.tb.cn/h.ju7CMdCOGPzMhZ2?tk=RqXP6lqWAn8) |
| **金属舵盘** | 15 个 | ¥3.50／个，小计 ¥52.50 | 连接舵机输出轴与关节，传递扭矩。 | [淘宝购买](https://item.taobao.com/item.htm?id=1099891150825&skuId=6323184222733) |
| **易拆装滑轮鞋**（选配） | 1 套 | ¥96.00／套 | 不用拆脚踝舵机和橙色上座，就能在普通鞋底和滑轮鞋之间切换。[安装图解](https://kissqy.github.io/Microduck-kissqy/build/roller.html) | [淘宝购买](https://item.taobao.com/item.htm?id=1112088440422&skuId=6336705006285) |

### 电池接入

**HUB V3 的所有接口均为 AMP2.0，香蕉取电板也使用 AMP2.0。** 选择成品 HAT／IMU／HUB V3、配套成品线与香蕉取电板，板卡和取电线束可直接插接，免焊装配。无开关款香蕉取电板 ¥39／块，配套成品线直插免焊。 [HUB V3 原理图与 PCB](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2)。

当前只提供 **HUB V3 全 AMP2.0 接口工程**。电池经香蕉取电板和匹配的 AMP2.0 成品线接入 CN1：**1 脚留空、2 脚 VIN（＋）、3 脚 GND（−）**。总线与电源分别使用对应配套线束，按实板丝印核对。[下载 HUB V3 原理图与 PCB](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2)。

## 鸭子本体

**飞特 HD1910 舵机线只需购买 1 包 AMP2.0 特软硅胶线材包（3P、24 AWG、双头反向），共 20 根。** 外围模块按 HAT／IMU 的板端接口选择配套成品转接线。[板卡用料与接头说明](hardware/AMP2.0-VERSION.md)

### 🦆 主控、舵机与外接模块

| 商品 / 指定型号与款式 | 计价单位 | 参考采购数量 | 小计 | 店铺 / 商品链接 |
| --- | --- | ---: | ---: | --- |
| **飞特 HD1910 串口总线舵机**<br>HD-1910-C001；HD-1910-C001<br>[飞特特约合作博主证明](docs/assets/feetech-kissqy-certificate.webp) | 只 | 15 | ¥1845.00 | 作者淘宝商品<br>[购买](https://e.tb.cn/h.jhmwoGCAcQbwZRt?tk=i4416azfdRS) |
| **Radxa ZERO 3W**<br>**1GB RAM**；无 eMMC、带排针 | 个 | 1 | ¥359.00 | 作者淘宝商品<br>[购买商品](https://item.taobao.com/item.htm?ft=t&id=1095121548583&skuId=6171971129812) |
| **忆捷 32GB TF 存储卡**<br>监控／记录仪款；32GB 即可；作者补充参考价 | 张 | 1 | ¥39.90 | 京东<br>[购买商品](https://item.jd.com/7363306.html) |
| **山泽双头高速读卡器**<br>SD／TF 卡同读；作者补充参考价；已有可复用 | 个 | 1 | ¥22.90 | 京东<br>[购买商品](https://3.cn/393kj-8k?jkl=@I2cIJ7xKJzv@) |
| **NP-F550 电池与双充套装**<br>【NP-F550补光灯专用▲2200mAh】2电+标准双充套裝；沣标 NP-F550 / 2200mAh / 2块电池＋标准双充 | 套 | 1 | ¥84.59 | fb数码旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=585415365001) |
| **IMX219 160度摄像头**<br>SKU：**IMX219 160度摄像头** | 个 | 1 | ¥64.35 | 树莓派零售商<br>[购买商品](https://item.taobao.com/item.htm?id=1083291197130&skuId=6300750750661) |
| **扬声器**<br>3525腔体-4Ω3W/喇叭；3525 腔体 / 4Ω 3W | 个 | 1 | ¥3.08 | 深圳市优信电子科技有限公司<br>[购买商品](https://item.taobao.com/item.htm?id=683920556900) |
| **盖世小鸡启明星2无线游戏手柄**<br>启明星2；蓝牙 / Xbox 模式 | 个 | 1 | ¥89.91 | 淘宝<br>[购买商品](https://e.tb.cn/h.j3ZcczhbdezbYBk?tk=1u6dTxTGFkS) |

### ⚙️ 轴承

| 商品 / 指定型号与款式 | 计价单位 | 参考采购数量 | 小计 | 店铺 / 商品链接 |
| --- | --- | ---: | ---: | --- |
| **6700 开式薄壁轴承**<br>6700开式【轴承钢·精品级】10\*15\*3MM；6700开式 / 10×15×3mm / 轴承钢精品级 | 只 | 5 | ¥9.70 | 优可吉轴承销售店<br>[购买商品](https://item.taobao.com/item.htm?id=625390659071) |
| **ET2216 薄壁轴承**<br>ET2216【精品级】16\*22\*4MM[轴承钢]；ET2216 / 16×22×4mm / 轴承钢精品级 | 只 | 12 | ¥34.92 | 优可吉轴承销售店<br>[购买商品](https://item.taobao.com/item.htm?id=733598659967) |
| **623ZZ 微型轴承**<br>订单款式：**623 内3外10厚4**；缝合怪版滑轮选配，**不计入基础合计** | 只 | 8 | ¥12.00 | EVT进口轴承<br>[购买商品](https://item.taobao.com/item.htm?id=618009195719) |

623ZZ 参考作者 2026-10-14 订单；另有 ¥0.50 运费，实付 ¥12.50。装机数量按滑轮方案确定。[配套打印文件与摆盘](hardware/3d-print-frankenduck/)。

### 🔩 螺丝

| 商品 / 指定型号与款式 | 计价单位 | 参考采购数量 | 小计 | 店铺 / 商品链接 |
| --- | --- | ---: | ---: | --- |
| **M2×4 十字盘头平尾自攻螺丝**<br>M2\*4[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×4 | 包（200个） | 1 | ¥3.03 | 固万基官方旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×5 十字盘头平尾自攻螺丝**<br>M2\*5[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×5 | 包（200个） | 1 | ¥0.00 | 固万基官方旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×6 十字盘头平尾自攻螺丝**<br>M2\*6[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×6 | 包（200个） | 1 | ¥3.31 | 固万基官方旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×8 十字盘头平尾自攻螺丝**<br>M2\*8[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2×8 | 包（200个） | 1 | ¥3.59 | 固万基官方旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×8 超薄平尾自攻螺丝**<br>HUB 板专用；超薄头防卡鸭脖；200 个包邮 | 包（200个） | 1 | ¥1.91 | 天猫<br>[购买商品](https://detail.tmall.com/item.htm?id=619742150926&skuId=5593142362558) |
| **M2×20 十字盘头平尾自攻螺丝**<br>铁镀镍 / 十字圆头 / 平尾自攻 / M2×20 | 包（200个） | 1 | ¥3.88（预算） | 固万基官方旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=534923831046) |
| **M2.6×8 十字盘头平尾自攻螺丝**<br>M2.6\*8[200只]镀镍；铁镀镍 / 十字圆头 / 平尾自攻 / M2.6×8 | 包（200个） | 1 | ¥3.59 | 固万基官方旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=534923831046) |
| **M2.6×12 螺丝**（选配）<br>**滑轮鞋支架专用**，下单时请选择 M2.6×12。 | 包（200只） | 1 | ¥3.20 | 固万基官方旗舰店<br>[购买商品](https://item.taobao.com/item.htm?id=534923831046) |
| **M2×5 金属舵盘平纹螺丝**<br>按安装位置选长度，费用另计。 | 包（200个） | 1 | ¥1.16 | [购买，选择 M2×5](https://detail.tmall.com/item.htm?id=16908083014&skuId=5505364984903) |
| **M2×6 金属舵盘平纹螺丝**<br>按安装位置选长度，费用另计。 | 包（200个） | 1 | ¥1.49 | [购买，选择 M2×6](https://detail.tmall.com/item.htm?id=16908083014&skuId=5505364984903) |

### 🔌 线材与接插件

| 商品 / 指定型号与款式 | 计价单位 | 参考采购数量 | 小计 | 店铺 / 商品链接 |
| --- | --- | ---: | ---: | --- |
| **AMP2.0 特软硅胶线材包（舵机线）**<br>3P · 24 AWG · 双头反向<br>每包 20 根，含 100 mm × 15 根、150 mm × 3 根、50 mm × 2 根。 | 包 | 1 | ¥68.00 | [淘宝购买](https://item.taobao.com/item.htm?id=1108248039996&spm=a213gs.v2success.0.0.67cf48318oNhwf&skuId=6171419308944) |

TF 卡使用忆捷 32GB 监控／记录仪款，作者补充参考价 ¥39.90；山泽双头高速读卡器（SD／TF 卡同读）按 1 个、¥22.90 计入。两项均已计入上方本体和整机小计；32GB 即可，已有读卡器可复用。

NP-F550按原订单「2200mAh，2电＋标准双充」套装计费。M2×5螺丝原订单为0元优惠金额，不代表常规售价。

<details>
<summary>📋 参考采购数量与接线说明（点击展开）</summary>

- **飞特 HD1910 串口总线舵机**：作者两次订单分别购入13只和2只，共15只；选择 HD-1910-C001 款式。
- **Radxa ZERO 3W**：已完成订单的主板款式；属于配套主控，不计入 HAT 86 个器件。
- **NP-F550 电池与双充套装**：按“NP-F550补光灯专用▲2200mAh，2电+标准双充套裝”原款式购买。
- **IMX219 160度摄像头**：店铺为 **树莓派零售商**，下单请选择 SKU **IMX219 160度摄像头**（SKU ID：`6300750750661`）。参考单价为 **¥64.35**，已计入上方合计；实际价格以下单时为准。
- **kissqy自制 ToF** 用随附的四芯线连接模块 J1 和 HAT J5，免焊接，无需另购线材。
- **扬声器**：按 3525 腔体／4Ω 3W 款式购买；确认插头与所购 HAT 接口匹配，使用对应成品线或成品转接线。
- **盖世小鸡启明星2无线游戏手柄**：按1只、参考价 **¥89.91** 计入鸭子本体及整机合计。选择上述型号，颜色及套装内容以商品页为准。
- **6700 开式薄壁轴承**：按订单参考采购数量计入，包含备料；尺寸顺序为内径×外径×宽度；两次订单为3只和2只。
- **ET2216 薄壁轴承**：按订单参考采购数量计入，包含备料；尺寸顺序为内径×外径×宽度；两次订单为10只和2只。
- **M2×4 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- **M2×5 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。原订单商品金额为0元（订单优惠），不代表常规售价。
- **M2×6 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- **M2×8 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- **M2×20 十字盘头平尾自攻螺丝**：按 1 包（200 只）备料，¥3.88 沿用原清单作为预算，实际价格以 M2×20 款为准。
- **M2.6×8 十字盘头平尾自攻螺丝**：每种买1包（200只），包含备料；按打印模型及对应安装位置选择长度；每包数量是备料数量。
- **舵机线**按整包计价，¥68 已计入本体和整机合计，无需按长度分别购买。

</details>

**[整机零件购买（淘宝）](https://e.tb.cn/h.jhmwoGCAcQbwZRt?tk=i4416azfdRS)**

## PCB

自制板器件与位号明细：

| PCB | 原详细清单 | 制作记录 |
| --- | --- | --- |
| **kissqy自制 HAT** · HAT-V5 | [86 个器件](hardware/README.md#完整位号bom) | [HAT](hardware/HAT-TIMELINE.md) |
| **kissqy自制 IMU** · IMU-TO-DLX-V2 | [25 个器件](hardware/README.md#完整位号bom) | [IMU](hardware/IMU-TIMELINE.md) |

**[🔧 查看PCB详细采购表与板子成本](hardware/README.md#采购清单)**

## 工具

**🧰 制作工具与耗材单独列出。** 包含锡膏、镊子、钢网、加热台、焊台、吸锡带、清洁用品和烧录调试工具。已有工具可继续使用，工具费用不计入鸭子本体总价。

**[🧰 查看工具与耗材清单](docs/BUILD-TOOLS.md)**

[📊 Excel历史快照（2026-10-13，最新采购以在线清单为准）](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/Microduck-HAT-IMU-Shopping-List-20261013.xlsx)


