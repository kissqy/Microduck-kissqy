[简体中文](MICRODUCK-BUILD-GUIDE.md) | **English** | [Русский](MICRODUCK-BUILD-GUIDE.ru.md)

# Microduck Feetech HD1910 replica: from budget to first walking

> [!WARNING]
> Only the **HAT, IMU and HUB** versions published in this repository are supported.
>
> No commercial organization has been authorized. For commercial use, [contact the author](https://github.com/kissqy/Microduck-kissqy/blob/main/docs/assets/purchase-wechat-qr.jpg) and follow the [license terms](https://github.com/kissqy/Microduck-kissqy/blob/main/LICENSE).

Microduck-kissqy is kissqy's working physical replica project based on Pollen Robotics Microduck 0.15.1, for **Radxa ZERO 3W, 15 Feetech HD1910 servos and this repository's HAT / torso IMU**. It includes a system image, a Chinese-language Robot Console, ready-made motion models, PCB projects and printing files. **Ordinary use starts with the released models; training your own is optional.**

**System Image R4, Robot Console V490, ZERO application V198, motion kernel V157 and Wi-Fi setup R10.** [Download the V490 console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [Baidu Drive · code emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) · [V490 release notes and upgrade steps](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490). [Image R1](releases/public-image-r1.en.md) and the verified V167 / control.43 baseline remain available. This release does not replace existing real-robot Known-Good records. Follow budget, shopping, assembly and first walking below. See the [release baseline and validation scope](../microduck-hd1910/docs/BASELINE.en.md). Source is available; the author's original additions carry personal noncommercial terms, while upstream and third-party components retain their respective licenses. See [component licensing](../microduck-hd1910/LICENSE).

## Start with these four questions

The interactive build pages below are in **Chinese**. This English guide retains the supporting instructions and reference links.

| Your question | Direct entry |
| --- | --- |
| **How much will it cost?** | [Scheme totals and cost breakdown (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/shopping.html) |
| **What should I buy?** | [Specifications, quantities and purchase links (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/shopping.html) |
| **How do I assemble it?** | [Printing, mechanical assembly and wiring (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/assembly.html) |
| **How do I make it walk?** | [Image, network, calibration and first walking (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/start.html) |

An assembled robot can start at step 4. For finding the robot's IP after imaging, see the [illustrated network guide (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/start.html#network).

## 1. How much will it cost?

**The assembled-board option has a priced reference subtotal of CNY 2996.62**: CNY 2709.62 for the reference body purchases (including the EAGET 32GB microSD card at CNY 39.90 and SAMZHE dual-head high-speed card reader at CNY 22.90), HAT CNY 119, IMU CNY 99 and HUB CNY 69. DIY board materials plus a basic tool allowance produce a reference range of CNY 3672.84–3912.84.

A 32GB microSD card is sufficient. One [SAMZHE dual-head high-speed card reader with simultaneous SD / TF card reading](https://3.cn/393kj-8k?jkl=@I2cIJ7xKJzv@) is included at the author's reference price of CNY 22.90; reuse an existing reader if available. Printing costs are additional, based on an actual quote or filament budget; no printer purchase is needed when using a printing service. The HUB is included at CNY 69; add battery-connection parts, other unpriced items and shipping. Historical quantities include spare stock. [Open the budget page to add your costs (Chinese) →](https://kissqy.github.io/Microduck-kissqy/build/shopping.html)

## 2. What should I buy?

Use the [interactive shopping list (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/shopping.html) for the default assembled-board route. The [historical shopping details](../DUCK-SHOPPING-LIST.en.md) retain order specifications and price references. The reference build uses ZERO 3W, 15 HD1910 servos, a camera, ToF, speaker, battery, HAT and a separate torso IMU. Prices are historical order references; check the included and excluded costs.

An assembled IMU needs no programming tools. For DIY boards, see the [tool list](BUILD-TOOLS.en.md) for soldering, reflow and flashing tools. Other controllers and servos are not automatically supported by this image or mechanical layout.

## 3. How do I assemble it?

**[Follow the assembly and wiring steps (Chinese) →](https://kissqy.github.io/Microduck-kissqy/build/assembly.html)** · **[Open the 3D assembly reference (Chinese) →](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#assembly-3d)** Rotate and zoom the model to inspect joint positions, IDs and orientation without connecting a robot. The model is a structural reference; use the printing and hardware guides for Feetech-specific parts, fasteners and wiring.

**Head assembly:** [Follow the five-step guide for the ToF R2, IMX219, ZERO and HAT](HEAD-ASSEMBLY.en.md), or [open the web photo steps (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos).

**Torso and legs:** [See the HUB harness, IMU mounting, leg assembly and head/neck photo references](BODY-ASSEMBLY.en.md), or [open their web assembly chapters (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#body-photos).

Download the [complete optimized FrankenDuck set](../hardware/3d-print-frankenduck/README.en.md). Choose plate 2 for the M4 LED face or plate 3 for the standard IMX219. Plate 8 contains the battery holder and standard shells. For a switch, use the matching shell and cap from plate 7 (square) or 10 (round). Plate 9 requires 90A TPU for soles and wheels. Roller shoes use 623ZZ bearings.

This page links the build stages; individual part instructions are on the printing page. File counts are not assembly quantities.

### Boards and power assembly

**HAT, IMU and HUB are three separate boards. Select each board on the [same product page](https://item.taobao.com/item.htm?id=1095121548583). The HUB costs CNY 69 and includes the main-power buffer capacitor to buffer transient servo loads and help prevent ZERO restarts caused by supply voltage dips.**

**All HUB V3 connectors use AMP2.0 and matching premade cables. The matching banana power board also uses AMP2.0; the new board is ¥39 each, with a right-angle connector. With the assembled boards, cables and banana board in hand, assembly can use plug-in connections without soldering.**

Use the current HUB V3: connect the battery through the banana power board and matching AMP2.0 cable to CN1. Positive goes to VIN (pin 2), negative to GND (pin 3), and pin 1 stays unconnected. Follow the board markings.

The [hardware guide](../hardware/README.en.md) contains PCB projects, parts tables and connector-version notes. See the [HAT build record](../hardware/HAT-TIMELINE.en.md) and [IMU build record and video](../hardware/IMU-TIMELINE.en.md).

**The author's assembled IMU comes with FT6 preflashed and needs no initial flashing; calibrate it for your robot after assembly.** Use the [IMU flashing guide](../hardware/IMU-FIRMWARE.en.md) for self-soldered boards, replacement MCUs, maintenance or upgrades. Imaging ZERO or upgrading robot services does not program the external IMU.

Follow the [assembly notes](ASSEMBLY-NOTES.en.md) for 5 GHz Wi-Fi and power connections. The HUB already includes the 1000 µF main-power buffer capacitor; no separate purchase is needed. Check its polarity, voltage rating and placement during assembly.

## 4. How do I make it walk?

**[Open the six-step first-walking route (Chinese) →](https://kissqy.github.io/Microduck-kissqy/build/start.html)** · [Illustrated console guide (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/start.html#downloads)

If your card already runs R3, keep it. If Wi-Fi is configured, start at step 3. The full V490 ZIP exceeds V360’s import limit, so launch V490 from a new folder. For older R2 cards, see the [archived V315 migration guide](../versions/v315/README.en.md).

1. Download [System Image R4](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) ([Baidu Netdisk mirror](https://pan.baidu.com/s/1QfAkOznJJiBTF9Yud40Fdw?pwd=k9wc), code `k9wc`) and write the compressed image directly to a microSD card using Armbian Imager.
2. At boot, wait for the Wi-Fi adapter and network service, then let ZERO try its saved networks. If no saved network connects, join the `Microduck-kissqy` hotspot and configure home Wi-Fi and a new login password. If setup does not open automatically, visit `http://10.42.0.1:8088`. A later disconnection does not automatically enable the hotspot; use the console to enable it manually. [Select the hotspot](assets/tutorials/mobile-wifi-hotspot.webp) · [Enter Wi-Fi and login details](assets/tutorials/mobile-wifi-setup.webp)
3. Download the [V490 desktop console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip), extract it completely into a new folder and close the old console. In the new folder, run `start.cmd` on Windows or `bash app/start.command` on macOS or Linux.
4. On a freshly flashed R4 card, find ZERO’s first IP in the router’s connected-device list. Place the duck on a stable surface and stop walking, autonomous behavior and AI. Connect V490 to ZERO over SSH and select **系统维护 → 随包固件 → 升级** (System Maintenance → Bundled firmware → Upgrade). Check that the console shows ZERO V198 and motion kernel V157.
5. After the upgrade, look for `kissqy <current IP>` in the Bluetooth device list on a phone or computer. Open `http://<current IP>:8091` on a phone on the same network to control the duck. The GitHub Pages demos use simulated data. [Mobile console guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en#mobile)

### Calibrate your own robot before movement

Check **zero position, direction and limits for all 15 joints, plus IMU mounting orientation**. A reference robot's calibration cannot replace calibration of your own assembly.

### Pair the physical gamepad

For GameSir Nova 2 Lite, complete pairing before HOME and walking. [View the V365 gamepad pairing and controls guide (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/start.html#gamepad-pairing).

<a href="assets/gamepad-buttons-guide.webp"><img src="assets/gamepad-buttons-guide.webp" alt="GameSir Nova 2 Lite pairing and controls for the Feetech version of Microduck Console V365 (Chinese)" width="780" /></a>

Inspect joint and pose feedback before HOME, hold and walking. Follow V490’s bundled instructions and runtime prompts for gamepad modes, roller movements and their conditions. The [V167 control guide](../microduck-hd1910/firmware/console/USER-GUIDE.en.md) remains a historical reference for that version. The [FAQ](MICRODUCK-FAQ.en.md) helps distinguish connection, service, communication and movement problems.

## Advanced: train your own movements

After first walking and everyday control with the released models, install Training Studio if you want to explore your own movements. The [R1.5.27 training guide](../microduck-hd1910/training-console/USER-GUIDE.en.md) covers environment preparation, queues, reward curves, simulation evaluation and model export. The public version provides 14 movement categories and 35 task recipes.

Workflow: prepare environment → choose task and parameters → queue and start → evaluate in simulation → export → check firmware and policy contracts → validate on the real robot. Robot Console and Training Studio are separate tools. Simulation success does not guarantee identical performance on every assembly.

## Demonstrations, validation and feedback

The [repository homepage](../README.en.md) retains seven separate real-robot clips. Treat each demonstrated result within its recorded conditions, rather than as validation of every action. See the [published validation scope](../microduck-hd1910/docs/BASELINE.en.md).

Report issues with hardware configuration, console version, running firmware identifier, reproduction steps and logs or video in [GitHub Issues](https://github.com/kissqy/Microduck-kissqy/issues). If these resources help your build, Star the repository to keep its update entry point handy.

Author: kissqy · [Original repository](https://github.com/kissqy/Microduck-kissqy) · [FAQ](MICRODUCK-FAQ.en.md) · [Documentation index](README.en.md)



## New banana power board · ¥39

The new banana power board is **¥39 each**, with a right-angle AMP2.0 connector and a matching premade cable to HUB V3 for solder-free assembly.

[接线 / Wiring](../hardware/BANANA-POWER.en.md)

| 电池触点端 / Battery contacts | 背面线束 / Rear wiring |
| --- | --- |
| ![Battery](assets/boards/banana-battery-front-white.jpg) | ![Wiring](assets/boards/banana-battery-rear-white.jpg) |

