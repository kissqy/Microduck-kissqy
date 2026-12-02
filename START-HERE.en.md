[简体中文](START-HERE.txt) | **English**

# Get started with kissqyduck Console V340

**Existing R3 users can upgrade from the desktop console. Use the R3 image for a new card.** [Download V340 (ZIP)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v340/kissqyduck-Console-Studio-V340.zip) · [V340 guide](versions/v340/README.en.md)

## What's new since V322

- **Standalone mobile console.** Use a phone browser for walking, head control, actions, expressions, video and system status. Once installed, the desktop console can be closed.
- **Shared AI.** Both consoles use the settings, API keys and conversation history on ZERO.
- **Find the duck’s IP via Bluetooth.** Once connected to Wi-Fi or a phone hotspot, the duck appears as `kissqy <current IP>` in the Bluetooth device list on a phone or computer. Read it without pairing, including after a network change. This requires the V340 components on ZERO.

## Setup and upgrade

1. **New card only.** Flash R3 and boot the duck. If it cannot join a saved network, join `Microduck-kissqy` (password `12345678`) and visit `http://10.42.0.1:8088` to set up Wi-Fi. Find the duck in the router's connected-device list for the first upgrade. [R3 image (.img.xz)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz) · [Baidu mirror](https://pan.baidu.com/s/1mGu_SiBGiYlzmvqPsVpfxw?pwd=km52) (code `km52`)
2. Extract the whole V340 ZIP. Run `start.cmd` on Windows or `bash start.command` on macOS/Linux. Connect to ZERO over SSH and run the upgrade under **系统维护 (System Maintenance)**. Stock R3 (`control.127`) upgrades to `control.128` and installs the mobile console. V322 machines already on `control.128` update only their device apps. Both paths keep the robot’s calibration.
3. Read the IP following `kissqy` in Bluetooth settings. On a phone on the same network, open `http://<IP>:8091`. For example, `kissqy 10.18.142.145` means `http://10.18.142.145:8091`.
4. Outdoors, give your phone hotspot the name and password of a Wi-Fi network the duck remembers. Turn on mobile data and the hotspot, power on the duck, then use the address from step 3.

Before first movement, verify this robot's calibration and follow **HOME → hold → walk**.

## Versions

- [V340 · current console](versions/v340/README.en.md)
- [R3 / V315 · archive](versions/v315/README.en.md)
- [V302 · archive](versions/v302/README.en.md)
- [R2 / V260 · archive](versions/v260/README.md)

## Historical releases

- [R1 image](https://github.com/kissqy/Microduck-kissqy/releases/tag/public-image-r1): control.40 and first-boot Wi-Fi R5.
- [Robot Console V167](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Console-R17-V167.zip): matching control.43 firmware.
- V167 / control.43 source is grouped in `versions/v167/microduck-hd1910/firmware/`; its console is in `console/`.
- Training Studio source remains in `microduck-hd1910/training-console/`.

V167 and V260 occupy separate directories under `versions/` and do not trigger automatic upgrades. The original root `microduck-hd1910/` source path remains available. The root `release-assets/` directory has moved to `versions/v167/release-assets/`; use the updated download links. See [Known-Good and validation scope](microduck-hd1910/docs/BASELINE.en.md). All three freshly flashed TF cards booted and opened the setup hotspot on first power-on. See `microduck-hd1910/LICENSE` for component licensing; third-party content retains its original terms.
