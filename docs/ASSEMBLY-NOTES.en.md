[简体中文](ASSEMBLY-NOTES.md) | **English** | [Русский](ASSEMBLY-NOTES.ru.md)

# 🔧 Assembly and operating notes

These notes record kissqy's experience assembling and running this project's real robot, dated October 22, 2026.

## Connect ZERO to 5 GHz Wi-Fi

**When using a wireless gamepad, connect the Radxa ZERO 3W to your router's 5 GHz Wi-Fi.** “5G Wi-Fi” here means the 5 GHz Wi-Fi band.

The author encountered interference between ZERO's 2.4 GHz Wi-Fi and the gamepad's 2.4 GHz wireless communication, causing network disconnections and SSH timeouts or failed connections. Configure this build to use **5 GHz Wi-Fi for ZERO** to avoid sharing the 2.4 GHz band with the gamepad.

- Enable the router's 5 GHz network. If band steering makes the selection unclear, give the two bands separate SSIDs and connect ZERO explicitly to the 5 GHz one.
- If connecting the gamepad causes network or SSH failures, first check ZERO's actual Wi-Fi band. An SSID containing “5G” alone does not confirm the band.
- Run this read-only command in ZERO's terminal to see the frequency of the current connection (marked `*` in `IN-USE`):

```bash
nmcli -f IN-USE,SSID,FREQ,SIGNAL device wifi list
```

## ToF and speaker connections

On the component side with the 40-pin header holes at the top, read J5 from top to bottom: ④ SCL, ③ SDA, ② 3.3 V (ToF VIN), ① GND. Speaker pins on J1 are ① SPK_R_P (+) and ② SPK_R_N (−). Keep pin 2 isolated from ground. [HAT pinout and wiring photo](../hardware/AMP2.0-VERSION.en.md#tof-and-speaker-wiring-guide) · [Online assembly guide](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hat-wiring)

## Battery power and HUB connection

The repository provides only the **all-AMP2.0 HUB V3 project**. Connect the battery through the banana power board and matching AMP2.0 cable to CN1: **pin 1 unconnected, pin 2 VIN (+), pin 3 GND (−)**. Use the matching power and bus cables and follow the board markings. [HUB V3 schematic and PCB](../hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2).

## The HUB includes the main-power buffer capacitor

**This repository’s HUB costs CNY 69 and includes the 1000 µF main-power buffer capacitor to buffer transient servo loads and help prevent ZERO restarts caused by supply voltage dips. No separate capacitor purchase or duplicate installation is needed.** Connect battery power to HUB VIN / GND.

- Check input polarity and capacitor polarity against the board markings.
- The capacitor buffers transient servo loads; the battery, wires and power contacts still need reliable connections.

[Documentation index](README.en.md) · [HAT / IMU / HUB board guide](../hardware/README.en.md)

## New banana power board · ¥39

The new banana power board is **¥39 each**, with a right-angle AMP2.0 connector and a matching premade cable to HUB V3 for solder-free assembly.

[接线 / Wiring](../hardware/BANANA-POWER.en.md)

| 电池触点端 / Battery contacts | 背面线束 / Rear wiring |
| --- | --- |
| ![Battery](assets/boards/banana-battery-front-white.jpg) | ![Wiring](assets/boards/banana-battery-rear-white.jpg) |
