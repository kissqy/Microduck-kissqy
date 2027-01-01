[简体中文](MICRODUCK-FAQ.md) | **English** | [Русский](MICRODUCK-FAQ.ru.md)

# Microduck Feetech replica FAQ: setup, calibration, IMU, gamepad Wi-Fi interference and power reboots

> [!WARNING]
> Only the **HAT, IMU and HUB** versions published in this repository are supported.
>
> No commercial organization has been authorized. For commercial use, [contact the author](https://github.com/kissqy/Microduck-kissqy/blob/main/docs/assets/purchase-wechat-qr.jpg) and follow the [license terms](https://github.com/kissqy/Microduck-kissqy/blob/main/LICENSE).

Applies to Radxa ZERO 3W, Feetech HD1910 servos, System Image R4, Robot Console V490 (bundled ZERO application V198 and motion kernel V157) and Wi-Fi setup R10. By kissqy, updated January 1, 2027. [Complete build guide](MICRODUCK-BUILD-GUIDE.en.md)

## What does a Microduck replica cost, and where is the BOM?

The [shopping guide and cost breakdown](../DUCK-SHOPPING-LIST.en.md) separate body parts, HAT, IMU and tools using historical orders. Check the stated scope for printing, equipment, consumables, labor and unpriced items; the priced-material subtotal is not everyone's final build cost.

## Where are the replica STL files and 3MF plates?

The [FrankenDuck printing guide](../hardware/3d-print-frankenduck/README.en.md) provides the single archive with 45 STLs, an 11-plate 3MF, previews and checksums. Choose plate 2 for the M4 LED face or plate 3 for the IMX219 face without LEDs.

## What do I download for the HD1910 build?

For a fresh installation, follow the [flashing guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en#flash). Download [System Image R4](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) ([Baidu mirror](https://pan.baidu.com/s/11XkGaAf47ePkGCNjC_KLCQ?pwd=6zyp), code `6zyp`) and [Robot Console V490 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) ([Baidu Drive · code emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb)). Add Training Studio R1.5.27 when training your own movements. Use the [Downloads table](../README.en.md#downloads-and-versions).

If you already have R3, keep your current card. The full ZIP exceeds V360’s import limit. Extract V490 completely into a new folder, close the old console and launch V490 from that folder. Place the duck on a stable surface and stop walking, autonomous behavior and AI. Connect V490 to ZERO over SSH and select **系统维护 → 随包固件 → 升级** (System Maintenance → Bundled firmware → Upgrade). Check that the console shows ZERO V198 and motion kernel V157.

For older R2 cards, see the [archived V315 migration guide](../versions/v315/README.en.md).

At boot, R4 waits for the Wi-Fi adapter and network service, then tries saved networks. If none connects, it opens the setup hotspot. A later disconnection does not automatically enable the hotspot; use the console to enable it manually.

## Where can I control the real duck?

On your computer, run V490, then enter ZERO’s SSH address and login details. Once the mobile console is installed on ZERO, a phone on the same network can open `http://<duck IP>:8091` with the computer turned off. The GitHub Pages demos use simulated data. [Mobile console guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en#mobile)

## How do I find the duck’s IP?

After the upgrade, let the duck join Wi-Fi or a phone hotspot. Open Bluetooth settings on a nearby phone or computer and look for `kissqy <current IP>` under available devices. You can read the address without pairing. When first installing the console on a fresh R4 card, look up ZERO’s address in the router’s connected-device list.

<a id="linux-ssh-askpass"></a>

## Why does the Linux console fail to connect with ssh-askpass permission denied?

**Symptoms:** The console reports SSH/sudo authentication or SSH port-forwarding failure, and the detailed log contains:

```text
ssh_askpass: exec(.../Microduck-Console-Studio-V260/ssh-askpass): Permission denied
Permission denied (publickey,password).
```

**Cause:** The Linux computer running the console cannot execute its local `ssh-askpass` password helper. A common cause is a missing execute permission after extraction. This error alone does not establish that ZERO's login password is wrong.

**Solution:**

1. On **the Linux computer running the console**, open the fully extracted console folder and open a terminal in that folder.
2. Restore execute permission for the helper:

   ```bash
   chmod u+x ./ssh-askpass
   ```

3. Return to the console and click **Reconnect**.

If the same `ssh_askpass: exec(...): Permission denied` error persists, check file and directory access permissions and whether the filesystem prohibits execution (`noexec`). If the helper error disappears but authentication still fails, verify ZERO's SSH address, username and password.

## Why flash the IMU separately after imaging ZERO?

ZERO and the IMU's STM32 are separate devices. The system image and robot services run on ZERO; a newly built IMU needs FT6 firmware. Downloads, SWD wiring and checks are in the [IMU guide](../hardware/IMU-FIRMWARE.en.md).

## Why does ZERO lose Wi-Fi or SSH when the gamepad connects?

The author encountered interference between 2.4 GHz Wi-Fi and the wireless gamepad. Configure ZERO to use **5 GHz Wi-Fi** and verify the actual frequency, not just the SSID. Commands and details are in the [assembly notes](ASSEMBLY-NOTES.en.md).

An SSH timeout alone does not establish interference. Also check whether ZERO rebooted and whether Wi-Fi stayed connected.

## Why does ZERO reboot during high-load servo movements?

In the author's build, missing main-input buffering made servo transients prone to triggering reboots. This project's assembly notes call for **1000 µF across the main power input**. Follow the [power notes](ASSEMBLY-NOTES.en.md) for placement, polarity and voltage rating. If reboots persist, inspect the battery, supply, wiring, connectors and voltage drop under load; a capacitor does not replace sufficient supply capability.

## Can I copy the author's calibration if directions or posture look wrong?

Do not copy it blindly. Verify your robot's joint zero positions, directions, limits and IMU mounting. Compare console feedback with physical movement before enabling policies. Increasing force does not correct wrong directions or mechanical assembly. Follow the [V490 release notes](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490), bundled instructions and runtime prompts. The [V167 guide](../microduck-hd1910/firmware/console/USER-GUIDE.en.md) remains a historical reference.

## Which HAT and IMU connector versions exist?

The repository provides only the AMP2.0-bus HAT / IMU and all-AMP2.0 HUB V3 projects. HAT speaker / microphone connectors use HP1.25; pin assignments and parts are listed in the [variant guide](../hardware/AMP2.0-VERSION.en.md). Projects and purchase links are on the [hardware page](../hardware/README.en.md); see the [HAT](../hardware/HAT-TIMELINE.en.md) and [IMU](../hardware/IMU-TIMELINE.en.md) build records.

## Must I remove servos to swap feet and rollers?

The current [FrankenDuck kit](../hardware/3d-print-frankenduck/README.en.md) includes a foot structure that accepts rollers without servo removal. Bearings are 623ZZ, 3 × 10 × 4 mm. Use the matching parts and material profiles. Plate 4 holds the brackets. Plate 9 contains the 90A TPU wheels and soles.

## Does training need ZERO? Does simulation prove real-robot performance?

Training Studio runs independently; training itself does not require ZERO. Read or import calibration when needed according to the guide. Assembly, calibration, dynamics and power differ between simulation and hardware, so simulation cannot replace physical validation. See the [training guide](../microduck-hd1910/training-console/USER-GUIDE.en.md).

## What should an issue report include?

Provide hardware and connector variants, console version, running firmware identifier, reproduction steps, symptoms and logs or video in [Issues](https://github.com/kissqy/Microduck-kissqy/issues). Distinguish connection failure, service startup failure, bus communication errors and movement problems.

[Build guide](MICRODUCK-BUILD-GUIDE.en.md) · [Documentation index](README.en.md) · [Repository](../README.en.md)
