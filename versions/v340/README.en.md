[简体中文](README.md) | **English**

# kissqyduck Console V340

[Download Console V340 (ZIP)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v340/kissqyduck-Console-Studio-V340.zip) · [GitHub release](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) · [R3 image for new cards](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz) · [Console source](console/) · [Matching firmware source](firmware/)

[Run from source](console/README-SOURCE.md) · [Firmware source and provenance](firmware/README-SOURCE.md)

**V340 is a console release. R3 remains the system image.** On an existing R3 card, connect from the desktop console and upgrade once under **System Maintenance**. Your phone can then operate the duck independently.

## Changes since V322

| Feature | What you can do |
| --- | --- |
| Mobile controls | Walk, switch to head control, play actions and expressions, trigger long and short calls, watch video, adjust volume or shut down. The status page shows servos, voltage and IMU data. |
| Shared AI | Both clients use the same AI service on ZERO. Read conversation history, ask about a photo and configure models and voices from either screen. Keys already saved on ZERO work on both. If a key was only on the PC, enter it once on either device. |
| Find the IP over Bluetooth | Once the duck joins a network, read `kissqy <current IP>` in a phone or computer’s system Bluetooth list without pairing. Use this after Wi-Fi setup, after changing networks, on a hotspot or whenever you forget the address. |
| Controls and audio | Press left on the desktop web gamepad to play dead. AI speech playback on the duck’s HAT speaker has been improved to reduce stuttering. |

## Upgrade an existing R3 card

Extract the entire V340 ZIP. Run `start.cmd` on Windows or `bash start.command` on macOS/Linux. Connect to ZERO over SSH from the desktop console and run the upgrade under **系统维护 (System Maintenance)**.

| Version on ZERO | Upgrade result |
| --- | --- |
| Stock R3 · `control.127` | Installs the bundled `control.128`, matching motion models and device apps, including the mobile console. Your calibration is retained. |
| V322 · `control.128` | Updates the device apps and retains the existing robot firmware, motion models and calibration. |

For a new card, flash the [R3 image](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz) ([Baidu mirror](https://pan.baidu.com/s/1mGu_SiBGiYlzmvqPsVpfxw?pwd=km52), code `km52`). For first-time Wi-Fi setup, join `Microduck-kissqy` (password `12345678`) and open `http://10.42.0.1:8088`. Use the router's connected-device list to find ZERO for its first upgrade.

## Find the duck’s address

With the V340 device components installed and the duck connected to Wi-Fi or a phone hotspot, open Bluetooth settings on a phone or computer. If the list shows `kissqy 10.18.142.145`, the duck's current IP is `10.18.142.145`. You can read it without pairing. On the same network, open `http://10.18.142.145:8091` in a browser, substituting the actual address each time.

### Use your phone outdoors

1. Give your phone hotspot the name and password of a Wi-Fi network the duck remembers. Turn on mobile data and the hotspot, then power on the duck.
2. Once the duck has joined, open your phone's Bluetooth settings. Read the IP after `kissqy` in the available-device list.
3. In the hotspot phone's browser, open `http://<actual IP>:8091`. When the page shows **ZERO 已连接 (ZERO connected)**, you can drive the duck and use online AI.

![Illustrated guide to connecting the duck outdoors](https://github.com/user-attachments/assets/2f132f27-e8ad-47f5-903f-f9d21afb0f73)
