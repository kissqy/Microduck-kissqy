[简体中文](AMP2.0-VERSION.md) | **English** | [Русский](AMP2.0-VERSION.ru.md)

# HAT / IMU / HUB V3 / R6 neck board / banana power board · AMP2.0 connector versions

**Only the latest AMP2.0 projects are provided:** HAT October 15, 2026, IMU November 13, 2026, HUB V3 November 14, 2026, the R6 neck integration board, and the unswitched banana power board. Use the matching AMP2.0 bus cables; HAT audio connectors use HP1.25.

## Download projects

| Hardware | Project | This version |
| --- | --- | --- |
| **HAT · AMP2.0** | [Download October 15 project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_HAT_REVA_SCH_2026-10-15.epro2) | AMP2.0 bus connectors, HP1.25 speaker / microphone connectors, added D5 LED and R34 1kΩ resistor. |
| **IMU · AMP2.0** | [Download November 13 project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_imu_to_dxl_RevA_V1_2026-11-13.epro2) | J1 bus connector uses AMP2.0; J2 remains the SWD 1×5 header. |
| **HUB V3 · AMP2.0** | [Download November 14 project](ProPrj_DXL_HUB_V3_2026-11-14.epro2) | Every connector uses AMP2.0, including the power input. |
| **Banana power board (unswitched)** | [Download the schematic and PCB](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [Personal non-commercial use](LICENSE) | Original design by community member 小鹏造旗舰. Thank you for generously sharing it. |
| **R6 neck integration board** | [Download the R6 project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2) · [Personal non-commercial use](LICENSE) | Mounts behind the two neck servos and routes the cables to the side. |

Each project includes the original schematic and PCB layout. The HAT has **86 schematic / 86 PCB components** the IMU **25 / 25**, and HUB V3 **6 / 6**. Exact HAT / IMU / HUB parts, quantities, and file SHA256 hashes are listed in [AMP2.0-BOM.json](AMP2.0-BOM.json).

## HUB V3 and plug-in power

**Every HUB V3 connector uses AMP2.0, including its power input; the banana power board also uses AMP2.0.** With assembled HAT / IMU / HUB V3 boards, matching pre-made cables and the banana power board, board and power-harness connections plug together without soldering. The new banana power board is ¥39 each, with a right-angle AMP2.0 connector.

Follow the V3 board markings. CN1 uses an A2007WR-3P right-angle power connector: pin 1 unconnected, pin 2 VIN and pin 3 GND.

## Connectors and added parts

Select the **exact model and pitch** below. The current projects and procurement tables use these connectors.

| Purpose | Reference | Exact part / specification | Project supplier ID | Qty per HAT + IMU set |
| --- | --- | --- | --- | ---: |
| **AMP2.0 bus socket** | HAT **J13, J14**; IMU **J1** | **CJT A2007WV-3P**, 3P, 2.0 mm, through-hole | [C225336](https://www.lcsc.com/product-detail/C225336.html) | **3** |
| **HP1.25 audio socket** | HAT **J1, J2, J9** | **CJT A1251WV-2P**, 2P, 1.25 mm, through-hole | [C225090](https://www.lcsc.com/product-detail/C225090.html) | **3** |
| **Added green LED** | HAT **D5** | **LTST-C190KGKT**, 0603, RX indicator | [C125094](https://www.lcsc.com/product-detail/C125094.html) | **1** |
| **Added current-limiting resistor** | HAT **R34** | **0603WAF1001T5E**, **1kΩ**, 0603 | [C21190](https://www.lcsc.com/product-detail/C21190.html) | **1** |

Use mating **AMP2.0 3P / HP1.25 2P** cable connectors and wire by the project pin numbers. R34 uses the same 1kΩ part as the IMU's existing R7, so one HAT + IMU set uses **2 resistors** of this model. The order-cost section is historical; price the current connectors and parts from the current BOM.

## Pin assignments

These assignments come from this version's PCB nets. Identify pins by their pad numbers.

| Connector | Pin 1 | Pin 2 | Pin 3 |
| --- | --- | --- | --- |
| HAT J13 / J14 · AMP2.0 | GND | BATT_IN | DXL_DATA |
| IMU J1 · AMP2.0 | GND | DXL_VDD | DXL_DATA |
| HAT J1 · speaker HP1.25 | SPK_R_P | SPK_R_N | — |
| HAT J2 · left microphone HP1.25 | GND | MIC_EXT_L_BIAS | — |
| HAT J9 · right microphone HP1.25 | GND | MIC_EXT_R_BIAS | — |

The added indicator path is **`GPIO15_UART_RX → R34 (1kΩ) → D5 → GND`**, providing a hardware RX indication on the HAT. In the retained HAT file, **TH1 and R33 are 0Ω / C21189**, and **U6 is SN74LVC1G125DBVR / C23654** (checked November 29, 2026).

IMU J2 remains **1=3V3, 2=SWDIO, 3=GND, 4=SWCLK, 5=NRST**. See the [FT6 flashing and checks guide](IMU-FIRMWARE.en.md). This publication adds the connector project variant.


**IMU update, 2026-11-13:** J1 footprint pads 1 and 3 exchange physical positions. Electrical numbering remains **1=GND, 2=DXL_VDD, 3=DXL_DATA**. Follow the updated PCB connector orientation when matching the cable; the SWD J2 pinout is unchanged. Only the November 13 AMP2.0 project is provided for download.

<a id="tof-and-speaker-wiring-photo"></a>

## ToF and speaker wiring guide

See the [five-step head assembly guide](../docs/HEAD-ASSEMBLY.en.md) for ToF mounting, the IMX219 ribbon, ZERO clearance and cable routing inside the head.

<a href="../docs/assets/hat-reva-amp20-tof-pinout.webp"><img src="../docs/assets/hat-reva-amp20-tof-pinout.webp" alt="HAT Rev.A connector locations and J5 ToF pin order, pins 4 to 1 from top to bottom" width="480" /></a>

Look at the component side of the AMP2.0 HAT Rev.A with the 40-pin header holes along the top. On this board J5 (SH1.0 / 4P) runs from pin 4 at the top to pin 1 at the bottom. Connect a separate ToF module by matching its pad labels to the HAT signals, or plug the M4 face board cable into J5.

| J5 pin, top to bottom | HAT signal | ToF module pad |
| --- | --- | --- |
| 4 | GPIO03_I2C_SCL | SCL |
| 3 | GPIO02_I2C_SDA | SDA |
| 2 | 3V3 (3.3 V) | VIN |
| 1 | GND | GND |

The speaker connects to J1 (HP1.25 / 2P). Pin 1 is SPK_R_P (+) and pin 2 is SPK_R_N (−). Keep the differential output on pin 2 isolated from ground. J2 is the left microphone and J9 is the right microphone.

<a href="../docs/assets/hat-tof-speaker-wiring-white.webp"><img src="../docs/assets/hat-tof-speaker-wiring-white.webp" alt="Wiring from HAT J5 to the ToF module and red/black speaker leads at J1" width="420" /></a>

On the separate ToF module in the illustration, the four wired pads on the left are VIN, GND, SCL and SDA from top to bottom. INT and LPn are left open. Check the labels on the board against the table above. Do not rely on wire colours.

[Online wiring guide and pin assignments](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hat-wiring)

[Current AMP2.0 projects](README.en.md) · [Duck shopping guide](../DUCK-SHOPPING-LIST.en.md) · [Homepage](../README.en.md)

