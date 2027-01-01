[简体中文](START-HERE.txt) | **English** | [Русский](START-HERE.ru.md)

# Get started with the latest kissqyduck Console

**Existing R3 users can upgrade from the desktop console. Use the R4 image for a new card.** [Download V490 console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [Baidu Drive · code emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) · [V340 archive](versions/v340/README.en.md)

[Download the R4 image](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [Baidu Drive · code k9wc](https://pan.baidu.com/s/1QfAkOznJJiBTF9Yud40Fdw?pwd=k9wc) · [Flashing guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en#flash)

## [V490 setup and release notes](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490) · 1 Jan 2027

1. Keep your existing R3 card. For a new card, follow the [R4 flashing and Wi-Fi guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en#flash) first.
2. Extract V490 into a new folder and close the old console. Start `start.cmd` on Windows or `bash app/start.command` on macOS/Linux. The full ZIP exceeds the V360 import limit.
3. Steady the duck and stop walking, autonomous behaviors and AI. Connect to ZERO using V490. Select **系统维护 → 随包固件 → 升级** (System Maintenance → Bundled Firmware → Upgrade).
4. Verify that the console shows ZERO V198 and motion kernel V157, then refresh the mobile page.

---

**Archived V340 guide below. Its firmware upgrade steps apply only to V340.**

## What's new since V322

- **Standalone mobile console.** Use a phone browser for walking, head control, actions, expressions, video and system status. Once installed, the desktop console can be closed.
- **Shared AI.** Both consoles use the settings, API keys and conversation history on ZERO.
- **Find the duck’s IP via Bluetooth.** Once connected to Wi-Fi or a phone hotspot, the duck appears as `kissqy <current IP>` in the Bluetooth device list on a phone or computer. Read it without pairing, including after a network change. This requires the V340 components on ZERO.

## Setup and upgrade

1. **New card only.** Flash R3 and boot the duck. If it cannot join a saved network, join `Microduck-kissqy` (password `12345678`) and visit `http://10.42.0.1:8088` to set up Wi-Fi. Find the duck in the router's connected-device list for the first upgrade.
2. Extract the whole V340 ZIP. Run `start.cmd` on Windows or `bash start.command` on macOS/Linux. Connect to ZERO over SSH and run the upgrade under **系统维护 (System Maintenance)**. Stock R3 (`control.127`) upgrades to `control.128` and installs the mobile console. V322 machines already on `control.128` update only their device apps. Both paths keep the robot’s calibration.
3. Read the IP following `kissqy` in Bluetooth settings. On a phone on the same network, open `http://<IP>:8091`. For example, `kissqy 10.18.142.145` means `http://10.18.142.145:8091`.
4. Outdoors, give your phone hotspot the name and password of a Wi-Fi network the duck remembers. Turn on mobile data and the hotspot, power on the duck, then use the address from step 3.

Before first movement, verify this robot's calibration and follow **HOME → hold → walk**.


[Website home](https://kissqy.github.io/Microduck-kissqy/?lang=en) · [Complete operation guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en)
