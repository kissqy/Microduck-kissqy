**简体中文** | [English](AMP2.0-VERSION.en.md) | [Русский](AMP2.0-VERSION.ru.md)

# HAT / IMU / HUB V3 / 鸭脖 R6 / 香蕉取电板 · AMP2.0 接口版

**仓库只保留最新 AMP2.0 工程：HAT 2026-10-15 版、IMU 2026-11-13 版、HUB V3 2026-11-14 版、鸭脖集成板 R6、无开关香蕉取电板。** 总线使用配套 AMP2.0 线束；HAT 音频接口为 HP1.25。

## 下载工程

| 硬件 | 工程 | 本版内容 |
| --- | --- | --- |
| **HAT · AMP2.0** | [下载 2026-10-15 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_HAT_REVA_SCH_2026-10-15.epro2) | 总线 AMP2.0，喇叭 / 麦克风 HP1.25，新增 D5 LED 与 R34 1kΩ 电阻。 |
| **IMU · AMP2.0** | [下载 2026-11-13 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_imu_to_dxl_RevA_V1_2026-11-13.epro2) | J1 总线接口改为 AMP2.0；J2 仍为 SWD 1×5。 |
| **HUB V3 · AMP2.0** | [下载 2026-11-14 工程](ProPrj_DXL_HUB_V3_2026-11-14.epro2) | 所有接口（含电源输入）均为 AMP2.0。 |
| **香蕉取电板（无开关）** | [下载原理图与 PCB](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [个人非商业复刻许可](LICENSE) | 该板由群友 小鹏造旗舰 原创 感谢群友无私奉献 |
| **鸭脖集成板 R6** | [下载 R6 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2) · [个人非商业复刻许可](LICENSE) | 固定在两只颈部舵机背面，将线束从侧面引出。 |

以上均为包含原理图和 PCB 的工程原文件。源文件中 HAT 为 **86 个原理图器件 / 86 个 PCB 器件**，IMU 为 **25 / 25**，HUB V3 为 **6 / 6**；HAT／IMU／HUB 的型号、用量及文件 SHA256 见 [AMP2.0-BOM.json](AMP2.0-BOM.json)。

## HUB V3 与免焊取电

**HUB V3 的所有接口均为 AMP2.0，香蕉取电板也使用 AMP2.0。** 选择成品 HAT／IMU／HUB V3、配套成品线与香蕉取电板，板卡和取电线束可直接插接，免焊装配。新版香蕉取电板 ¥39／块，配套成品线直插免焊。

按 V3 实板丝印核对接线与极性。CN1 为 A2007WR-3P 三针卧式电源口：1 脚留空、2 脚 VIN、3 脚 GND。

## 选购接口和新增器件

按下面的**完整型号和间距**选择；当前工程与采购表统一使用这些接口。

| 用途 | 位号 | 型号 / 规格 | 工程料号 | 一套 HAT + IMU 用量 |
| --- | --- | --- | --- | ---: |
| **AMP2.0 总线插座** | HAT **J13、J14**；IMU **J1** | **CJT A2007WV-3P**，3P、2.0 mm、直插 | [C225336](https://www.lcsc.com/product-detail/C225336.html) | **3** |
| **HP1.25 音频插座** | HAT **J1、J2、J9** | **CJT A1251WV-2P**，2P、1.25 mm、直插 | [C225090](https://www.lcsc.com/product-detail/C225090.html) | **3** |
| **新增绿色 LED** | HAT **D5** | **LTST-C190KGKT**，0603，RX 指示 | [C125094](https://www.lcsc.com/product-detail/C125094.html) | **1** |
| **新增限流电阻** | HAT **R34** | **0603WAF1001T5E**，**1kΩ**、0603 | [C21190](https://www.lcsc.com/product-detail/C21190.html) | **1** |

线束的配套插头也按本版的 **AMP2.0 3P / HP1.25 2P** 选择，按工程针号接线。R34 与 IMU 原有 R7 使用同一 1kΩ 型号，整套两块板共用该型号 **2 只**。制作成本中的订单价格为历史参考；当前接口与器件按本页及现行 BOM 重新核价。

## 接口针序

以下针序读取自本版 PCB 网络；按焊盘针号辨认方向。

| 接口 | 1 脚 | 2 脚 | 3 脚 |
| --- | --- | --- | --- |
| HAT J13 / J14 · AMP2.0 | GND | BATT_IN | DXL_DATA |
| IMU J1 · AMP2.0 | GND | DXL_VDD | DXL_DATA |
| HAT J1 · 喇叭 HP1.25 | SPK_R_P | SPK_R_N | — |
| HAT J2 · 左麦克风 HP1.25 | GND | MIC_EXT_L_BIAS | — |
| HAT J9 · 右麦克风 HP1.25 | GND | MIC_EXT_R_BIAS | — |

新增指示灯链路为 **`GPIO15_UART_RX → R34（1kΩ）→ D5 → GND`**，属于 HAT 硬件 RX 指示。仓库现存 HAT 文件中，**TH1、R33 均为 0Ω／C21189**，**U6 为 SN74LVC1G125DBVR／C23654**（2026-11-29 核对）。

**IMU 2026-11-13 更新：**J1 封装的 1、3 脚实际位置对调，电气编号仍为 **1=GND、2=DXL_VDD、3=DXL_DATA**。插头朝向和线束对应以新版 PCB 为准，不沿用旧版外观判断左右位置。当前只提供 2026-11-13 AMP2.0 工程下载。

IMU 的 J2 针序保持 **1=3V3、2=SWDIO、3=GND、4=SWCLK、5=NRST**；烧录与检查入口见 [IMU FT6 固件指南](IMU-FIRMWARE.md)。本次发布为接口工程更新。


<a id="tof-与喇叭实拍接线"></a>

## ToF 与喇叭接线图解

完整安装顺序见 [头部安装与接线 · 五步图解](../docs/HEAD-ASSEMBLY.md)，包含 ToF 固定、IMX219 排线、ZERO 间距与头壳内走线。

<a href="../docs/assets/hat-reva-amp20-tof-pinout.webp"><img src="../docs/assets/hat-reva-amp20-tof-pinout.webp" alt="HAT Rev.A 接口与 ToF 线序，J5 从上往下为 ④ 到 ①" width="480" /></a>

看 HAT Rev.A · AMP2.0 的元件面，40 针双排孔在上。J5（SH1.0 / 4P）最上方是 ④，最下方是 ①。独立 ToF 模块按两端信号名接线，使用鸭脸集成板时将配套 4P 线插入 J5。

| J5 针号（从上到下） | HAT 信号 | ToF 模块焊孔 |
| --- | --- | --- |
| 4 | GPIO03_I2C_SCL | SCL |
| 3 | GPIO02_I2C_SDA | SDA |
| 2 | 3V3（3.3 V） | VIN |
| 1 | GND | GND |

喇叭接 J1（HP1.25 / 2P）。① SPK_R_P（＋），② SPK_R_N（−）。② 是喇叭差分输出，勿接 GND。J2 接左麦克风，J9 接右麦克风。

<a href="../docs/assets/hat-tof-speaker-wiring-white.webp"><img src="../docs/assets/hat-tof-speaker-wiring-white.webp" alt="HAT J5 的 ToF 四线接法及 J1 喇叭红黑线" width="420" /></a>

图中独立 ToF 模块左侧接线的四个焊孔自上而下是 VIN、GND、SCL、SDA。INT、LPn 留空。按实板丝印和上表核对信号，不按图中的线色判断。

[在线装配页：查看接线图与线序](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hat-wiring)

[当前 AMP2.0 工程总入口](README.md) · [鸭子采购总清单](../DUCK-SHOPPING-LIST.md) · [项目首页](../README.md)

