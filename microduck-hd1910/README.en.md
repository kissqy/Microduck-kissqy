[简体中文](README.md) | **English**

# Microduck HD1910 · compatibility directory

Current and earlier versions are listed in [versions/](../versions/). This directory retains the original V167 source and its documentation.

A Feetech HD1910 adaptation based on official Microduck **0.15.1**, including robot firmware, the R17 Robot Console, and an independent Training Studio. Reference hardware: Radxa ZERO 3W, official chassis, and 15 HD1910 servos. This is a personal community project with no official affiliation to Pollen Robotics.

**Source-available under component licenses. Original material explicitly covered by personal noncommercial terms requires written permission for commercial or organizational use. Other material retains its applicable license. See [LICENSE](LICENSE).**

**Console Studio V490 · ZERO application V198 and motion kernel V157 · R4 system image** · [R4 image (.img.xz)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [R4 image on Baidu Netdisk](https://pan.baidu.com/s/1QfAkOznJJiBTF9Yud40Fdw?pwd=k9wc) (code `k9wc`) · [V490 console (.zip)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [Baidu Drive · code emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) · [V490 release notes](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490)

**The author's assembled IMU is pre-flashed with FT6; no initial flashing is needed. Calibrate it after installation.** For a new self-soldered board, replacement MCU or maintenance, see the [FT6 guide](../hardware/IMU-FIRMWARE.en.md); installing robot-service firmware on ZERO does not program the external IMU.


> **V340 highlights (archive)**
>
> Use the phone browser to drive the duck, watch live video and use the same AI configuration and conversation as on the desktop. The mobile console runs on Zero, so the computer can be turned off.
>
> **Find the duck’s IP over Bluetooth.** Once the updated duck joins Wi-Fi or a phone hotspot, look for `kissqy <IP>` in the Bluetooth device list on a nearby phone or computer. No pairing is needed. Use this IP for desktop SSH or open `http://<IP>:8091` on the same network. [Outdoor setup guide with pictures](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340)

## Current release and separate source

| Component | Version | Source or release |
| --- | --- | --- |
| Robot firmware and device services | Bundled with V490 · ZERO application V198 · motion kernel V157 | [Upgrade from R3](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490) |
| Robot Console | Studio V490 | [Console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) |
| Public system image | R4 · R10 Wi-Fi | [Image](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) |
| Training Studio | R1.5.27 | [Training Studio guide](training-console/README.en.md) |
| Historical robot firmware and console | V167 / control.43 | [V167 firmware](../versions/v167/microduck-hd1910/firmware/) · [V167 console](../versions/v167/microduck-hd1910/firmware/console/) |

V260 source is grouped under `versions/v260/`; V167 source and build assets are grouped under `versions/v167/`, preserving their original internal paths. This compatibility directory retains V167 / control.43. Historical validation records are listed in [the baseline](docs/BASELINE.en.md).

## Download and use

If you already use R3, start at step 3 and keep your current card.

1. [Download Image R4](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) and flash it to a microSD card using the [flashing guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en#flash).
2. If the system cannot connect to saved Wi-Fi on boot, join `Microduck-kissqy` (password `12345678`), then configure home Wi-Fi and a new system login password. If the page does not open automatically, visit `http://10.42.0.1:8088`.
3. [Download the V490 console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip), extract it into a new folder and close the old console. In the new folder, run `start.cmd` on Windows or `bash app/start.command` on macOS or Linux. The local page is `http://127.0.0.1:8090`.
4. Connect to Zero using `username@robot-IP`. On a freshly flashed R4 card, find the IP in the router’s connected devices after Wi-Fi setup. Place the duck on a stable surface and stop walking, autonomous behavior and AI. In V490, select **System Maintenance → Bundled Firmware → Upgrade**. Verify that the console shows ZERO V198 and motion kernel V157, then refresh the mobile console.
5. Open `http://<IP>:8091` from a phone on the same network. Before walking, check your robot’s calibration and follow **HOME → hold → walk**.
6. For training, [download Training Studio R1.5.27](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip), run `start-training.cmd` or `bash start-training.command`, and open `http://127.0.0.1:8092`.

Training uses an NVIDIA GPU and Linux / WSL2. Install Git and [uv](https://docs.astral.sh/uv/getting-started/installation/) first. Initial environment preparation downloads a pinned training engine and dependencies. There are currently 14 action categories and 35 task recipes; see the [training user guide](training-console/USER-GUIDE.en.md).

## Using the source

- V315 archive · [Console and native source](../versions/v315/README.en.md) · [HAT servo numbering guide](https://kissqy.github.io/Microduck-kissqy/console-v315/en.html#numbering)
- V260 console and firmware: [independent source tree](https://github.com/kissqy/Microduck-kissqy/tree/main/versions/v260) and [resource restoration / build guide](https://github.com/kissqy/Microduck-kissqy/blob/main/versions/v260/README.md).
- Historical V167 Robot Console launcher: `versions/v167/microduck-hd1910/firmware/console/start.cmd` or `start.command` from the repository root.
- Training Studio launcher: `training-console/start-training.cmd` or `start-training.command`.
- Historical V167 firmware compilation: [BUILD.md](../versions/v167/microduck-hd1910/docs/BUILD.en.md). Compilation is not required for daily use.
- Release versions and validation scope: [BASELINE.md](docs/BASELINE.en.md). Provenance and checksums: [PUBLICATION-MANIFEST.json](PUBLICATION-MANIFEST.json).
- Licensing and third-party sources: [LICENSE](LICENSE) · [THIRD-PARTY.md](docs/THIRD-PARTY.en.md).

[Historical R1 image](https://github.com/kissqy/Microduck-kissqy/releases/tag/public-image-r1) · [V167 console ZIP](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Console-R17-V167.zip) · [control.43 firmware guide](../versions/v167/release-assets/README.en.md). Each robot needs its own joint zero, direction, limit, and IMU checks; publication of source does not expand the original real-robot acceptance scope.

Licensing details: [software and self-trained model rights](docs/SOFTWARE-MODEL-RIGHTS.en.md) · [model provenance](docs/MODEL-PROVENANCE.en.md) · [component licenses](LICENSE).
