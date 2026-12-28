[简体中文](BANANA-POWER.md) | **English** | [Русский](BANANA-POWER.ru.md)

# Banana battery power board · AMP2.0

The unswitched banana power board is **¥39 each**, with a right-angle AMP2.0 connector and a matching premade cable to HUB V3 for solder-free assembly.

Original design by community member 小鹏造旗舰. Thank you for generously sharing it.

[Download the EasyEDA Pro project (schematic and PCB)](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [Personal non-commercial use](LICENSE)

Individuals may download, modify and build the design for personal use. Free sharing must retain the attribution and license notices. Manufacturing boards for sale, selling them in kits and other commercial or organizational uses require prior written permission from project maintainer kissqy.

![AMP2.0 banana power board](../docs/assets/boards/banana-white.png)

## Installation and wiring

> [!WARNING]
> **Mount the banana power board on the 3D-printed battery backplate before use.**<br>
> Reversing the battery polarity can burn out the mainboard.

<a href="../docs/assets/tutorials/banana-board-battery-backplate.webp"><img src="../docs/assets/tutorials/banana-board-battery-backplate.webp" width="420" alt="Banana power board mounted on the white 3D-printed battery backplate, with GND and BAT+ marked on either side of the socket" /></a>

Secure the board at the top of the backplate and leave room for the white right-angle connector. Check that GND (negative) and BAT+ (positive) match the battery terminals before inserting the two gold pins into the NP-F550 battery.

Connect the matching premade power cable to HUB V3 CN1: VIN → pin 2, GND → pin 3; pin 1 is NC. Match actual silkscreen and continuity, not wire color. The third housing position is not servo DATA.

| Battery contact end | Cable routing and rear mounting |
| --- | --- |
| ![Battery contacts](../docs/assets/boards/banana-battery-front-white.jpg) | ![Installed wiring](../docs/assets/boards/banana-battery-rear-white.jpg) |

[3D assembly](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?component=hub#assembly-3d) · [Shopping list](../DUCK-SHOPPING-LIST.en.md)

The 3D board is an assembly display approximation based on these photographs and the recorded board envelope; it is not a fabrication model.
