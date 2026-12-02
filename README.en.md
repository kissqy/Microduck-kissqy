<!-- duck-king-video:start -->
<a href="https://www.bilibili.com/video/BV1kuyjzjEC1/"><img src="docs/assets/duck-king-video-banner.svg" width="1200" alt="Duck King teaches you to build a Microduck · Watch kissqy's video tutorial on Bilibili" /></a>
<!-- duck-king-video:end -->

[简体中文](README.md) | **English** · [Gitee repository](https://gitee.com/kissqy/microduck-kissqy)

<div align="center">

# 🦆 Microduck · Feetech HD1910 Replica

**Build a walking robot duck, try supplied movements, then explore Chinese AI and training.**

Radxa ZERO 3W · 15 × Feetech HD1910 · Matching HAT / IMU / HUB

</div>

**🦆 Console Studio V340**　[Download the V340 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v340/kissqyduck-Console-Studio-V340.zip) · [Release notes and illustrated guide](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) · [Source](versions/v340/console/)

- **Control the duck from a phone.** Walk, move its head, trigger expressions, watch live video and check system status from a browser. The computer can be turned off.
- **Use the same AI from either device.** The phone and desktop share the AI settings, saved key and conversation history on Zero.
- **Find the duck’s IP by Bluetooth.** Once the duck joins home Wi-Fi or a phone hotspot, look for a name like `kissqy 10.18.142.145` in the Bluetooth list on a nearby phone or computer. You can read the address without pairing.

Existing R3 owners can upgrade their card from **System Maintenance** in V340. For a new card, use the [R3 image](#downloads-and-versions).

**Microduck-kissqy** is kissqy's personal Feetech HD1910 biped robot duck replica, based on [Pollen Robotics Microduck](https://github.com/pollen-robotics/microduck) **0.15.1**.

- **Building and operation:** system image, Chinese Robot Console, supplied ONNX motion policies, DIY HAT / torso IMU / HUB and HD1910-adapted 3D printing files (STL / 3MF).
- **Interaction and research:** Chinese AI voice, camera vision and action calls, plus a separate reinforcement-learning Training Studio.

[Real robots](#real-robot-videos-and-photos) · [Why kissqy](#why-choose-microduck-kissqy) · [Build](#build-your-duck) · [Downloads](#downloads-and-versions) · [Hardware / printing](#hardware-and-printing) · [Console / AI](#chinese-robot-console-and-ai) · [Training](#train-your-own-movements) · [Usage](#usage-and-licensing)


---

## Build your duck

**A normal build does not require training your own policy.** Assemble, flash and calibrate, then use the matching supplied models.

<table width="100%">
  <tr>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/shopping.html"><b>① Budget and shopping</b></a><br><br>Open the itemized shopping list with reference prices for servos, controller, boards and parts.<br><sub>What should I buy?</sub></td>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/assembly.html"><b>② How do I assemble it?</b></a><br><br>Follow the 3D structure, component assembly, servo orientation and connections.<br><sub>Assembly and wiring</sub></td>
  </tr>
  <tr>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/start.html"><b>③ Get the duck moving</b></a><br><br>Flash, connect to Wi-Fi, calibrate and use the matching supplied policies.<br><sub>Flash and first walk</sub></td>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/advanced.html"><b>④ Advanced play (optional)</b></a><br><br>Explore this when training a new movement or learning reinforcement learning.<br><sub>Normal builds require no initial training</sub></td>
  </tr>
</table>

Skip stages you have already completed. **The first three stages complete a normal build; stage 4 is optional.**

[Three-stage route (中文)](https://kissqy.github.io/Microduck-kissqy/build/) · [English build guide and FAQ](https://kissqy.github.io/Microduck-kissqy/guides/en.html) · [Written guide](docs/MICRODUCK-BUILD-GUIDE.en.md) · [Shopping list](DUCK-SHOPPING-LIST.en.md) · [FAQ](docs/MICRODUCK-FAQ.en.md)

<sub>The stage pages are in Chinese. See the English guide for the same steps. [Gitee repository](https://gitee.com/kissqy/microduck-kissqy) · [R3 image on Baidu Netdisk](https://pan.baidu.com/s/1mGu_SiBGiYlzmvqPsVpfxw?pwd=km52) (code `km52`) · [V340 console release on GitHub](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340)</sub>


---

### 🖨️ Complete printing set · FrankenDuck

Community improvements and the author's real-robot modifications are collected into a **complete set of structural models and reference plate layouts**. Explore standard feet and roller setups, from printing and assembly to a working robot.

[MakerWorld model and print profile →](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-feng-he-guai-ban#profileId-3849553) · [Printing files, plate previews and assembly notes →](hardware/3d-print-frankenduck/README.en.md)

[STL / 3MF file directory](hardware/3d-print-frankenduck/)

## Real-robot videos and photos

### 🏆 One-legged balance · A new training milestone

The author’s self-trained one-legged balance has been demonstrated on a physical HD1910 robot. The video below shows the real robot; build, calibration and training references are available in this repository.

<a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery"><img width="900" alt="Microduck one-legged balance video and WeChat community QR code — click to watch, scan to join" src="docs/assets/community-one-leg-banner-group4-20261130.jpg" /></a>

<sub>The Group 4 QR code is valid before December 7, 2026.</sub>

### 🎬 More real-robot videos

<!-- Nonbreaking spacer keeps GitHub video columns at a consistent minimum width. -->
<table>
<tr>
  <td width="360" valign="top"><video aria-label="New robot video 1" src="https://github.com/user-attachments/assets/02fb6868-f065-410f-9eaa-304ac3960e17" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="New robot video 2" src="https://github.com/user-attachments/assets/3cee1526-86f9-4763-92ae-706c8816d8e4" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="New robot video 3" src="https://github.com/user-attachments/assets/bc18f817-871f-45aa-9c91-64fe6f04ee5f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="New robot video 4" src="https://github.com/user-attachments/assets/2d98e2c5-3135-4316-ab43-ffc6b0b2101f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="New robot video 5" src="https://github.com/user-attachments/assets/fc265461-3bab-4ecd-8a82-e4981d8194c4" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/008bb58b-7bbd-4de7-9687-9b6ef2d42ed7" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/0a3edb38-0c25-429a-b552-94ea04881bf3" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/0ec5b46b-1ec0-483a-a95d-3b3f307e155f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/d09a6bfe-7a28-4266-ba90-de2b331472ad" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/a604c0e0-af01-413f-ab00-99ccd26db8d5" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/4508d91c-e91c-40f4-8c3e-5ca5a3f959c3" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/fd0dfafd-dd02-4852-940c-33706c287e9d" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/693a3272-d814-42f6-86b3-be5cb3b35b0f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
</tr>
</table>

[🎬 Watch all real-robot videos →](https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#more-videos)

<p><b>📷 Out with Microduck</b> · <a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-gallery">7 photos · Click to browse the gallery →</a></p>

<table>
<tr>
<td><a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-04"><img width="90" alt="Microduck outdoor photo 4" src="docs/assets/showcase/outdoor-04-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-07"><img width="90" alt="Microduck outdoor photo 7" src="docs/assets/showcase/outdoor-07-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-03"><img width="90" alt="Microduck outdoor photo 3" src="docs/assets/showcase/outdoor-03-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-05"><img width="90" alt="Microduck outdoor photo 5" src="docs/assets/showcase/outdoor-05-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-02"><img width="90" alt="Microduck outdoor photo 2" src="docs/assets/showcase/outdoor-02-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-06"><img width="90" alt="Microduck outdoor photo 6" src="docs/assets/showcase/outdoor-06-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/one-leg-balance.html?v=20261119-gallery#photo-01"><img width="90" alt="Microduck outdoor photo 1" src="docs/assets/showcase/outdoor-01-thumb.webp" /></a></td>
</tr>
</table>

<sub>These clips show the real robot. The console demos below use simulated data; they cannot connect to a robot or run training.</sub>


---

<!-- replica-choice:start -->
## Why choose Microduck-kissqy?

**A complete duck-building route, from zero to advanced play.**

Software, hardware, ready-to-use motion policies, **Feetech HD1910-adapted printing parts**, tutorials and a separate Training Studio are provided together—from purchasing, printing and assembly through flashing, networking and calibration, then everyday use, Chinese AI and training new movements.

<table width="100%">
  <tr>
    <td width="400" valign="top"><b>🦆 Supplied movements, no initial training</b><br><br>Walking, sit/stand, picking, forward rolls, left/right kicks and roller swizzle, crouch, spin and get-up resources.<br><br><sub>Assemble, flash and calibrate your own robot before using its matching release policies.</sub></td>
    <td width="400" valign="top"><b>🎮 Chinese console and AI interaction</b><br><br>Graphical connection, servo/IMU calibration, live 3D pose, joint feedback, camera, gamepad and firmware maintenance. V340 gives phones and computers access to the same on-device AI service for conversation, image recognition, voices, personas and actions.<br><br><sub>AI requires service credentials and network access.</sub></td>
  </tr>
  <tr>
    <td width="400" valign="top"><b>🔧 Coordinated hardware and software</b><br><br>HAT / IMU / HUB designs, parts lists, printing, wiring, image and firmware are provided together. Fabricate the boards or choose assembled ones.<br><br><sub>Reference configuration: ZERO 3W and 15 HD1910 servos; other boards and mechanical changes require compatibility checks.</sub></td>
    <td width="400" valign="top"><b>🧠 Author-trained results and training tools</b><br><br>Model provenance and physical demonstrations, plus a separate Training Studio for task recipes, queues, reward curves, simulation evaluation and ONNX export.<br><br><sub>Complete a reference duck with existing results, then research new skills when needed.</sub></td>
  </tr>
</table>

**This project is a major source of HD1910 motion resources in the community.**

fanhao's image model notice credits **10 models to kissqy** and records retaining their original weights. [Read the attribution](https://github.com/fanhao375/microduck-replica/blob/master/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt).

**[Our advantages first, then what other repositories are missing →](https://kissqy.github.io/Microduck-kissqy/compare/en.html?v=20261118-short)**

<sub>Comparison evidence cutoff: <b>2026-11-18</b>; reviewed public versions only.<br>[Text edition and evidence](docs/MICRODUCK-COMPARISON.en.md) · Official Microduck, Luwu XGO-Duck, AI-FanGe, fanhao375, OpenMicroDuck and this project.</sub>
<!-- replica-choice:end -->


---

## Downloads and versions

**V340 is the current console release. New cards use the R3 image. Existing R3 cards can upgrade in place.**

For Radxa ZERO 3W with Feetech HD1910. R3 uses a single MBR partition and includes 11 ONNX models and R10 boot-time Wi-Fi.

| What you need | Version | Download | Guide |
| --- | --- | --- | --- |
| Flash a new TF card | R3 · R10 Wi-Fi | [Download R3 image](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz) · [Baidu Netdisk](https://pan.baidu.com/s/1mGu_SiBGiYlzmvqPsVpfxw?pwd=km52) (code `km52`) | [Flashing guide](https://kissqy.github.io/Microduck-kissqy/build/start.html) |
| Upgrade an existing card for phone control and IP discovery | V340 · bundled firmware `control.128` | [Download V340 console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v340/kissqyduck-Console-Studio-V340.zip) | [Upgrade and usage guide](versions/v340/README.en.md) |
| **Separate Training Studio · optional** | R1.5.27 | [Download ZIP](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip) | [Training guide](microduck-hd1910/training-console/README.en.md) |

On a computer, connect V340 to Zero and open **System Maintenance → bundled firmware → Upgrade**. On R3 with `control.127`, this installs `control.128`, restores the bundled models and keeps calibration. Devices already on `control.128` update only the Zero applications and keep both models and calibration.

For a freshly flashed R3 card, complete Wi-Fi setup and find the duck’s IP in the router’s connected-device list for the first upgrade. After upgrading, you can read the IP from its Bluetooth name.

<details>
<summary>Earlier releases · V315, V302, R2 / V260 and R1 / V167</summary>

- [V315 features and HAT numbering guide](https://kissqy.github.io/Microduck-kissqy/console-v315/en.html) · [R3 image and V260–V315 release history](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v313)
- [V302 console](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v302) · [R2 / V260](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v260) · [R2 on Gitee](https://gitee.com/kissqy/microduck-kissqy/releases/tag/console-studio-v260)

- [System Image R1](https://github.com/kissqy/Microduck-kissqy/releases/download/public-image-r1/microduck-zero3w-0.15.1-R1.img.xz) includes control.40 and first-boot Wi-Fi R5.
- [Robot Console R17 V167](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Console-R17-V167.zip) includes control.43; [historical firmware guide](versions/v167/release-assets/README.en.md).
- V167 firmware and console source are grouped under [versions/v167/](versions/v167/README.en.md); V260 source is under [versions/v260/](versions/v260/). The original root source path remains for compatibility; the former root `release-assets/` directory is retired in favor of the V167 version archive.

</details>


---

## Hardware and printing

### 🔧 DIY HAT, IMU and HUB

Designed and laid out by the author, refined through real-robot use and **SMT assembled by JLCPCB**. Design projects, parts lists and fabrication records are available.

<table width="100%">
  <thead>
    <tr>
      <th width="25%" align="center">HAT</th>
      <th width="25%" align="center">HUB</th>
      <th width="25%" align="center">IMU</th>
      <th width="25%" align="center">Banana power board</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td align="center"><a href="docs/assets/boards/hat-white.webp"><img src="docs/assets/boards/hat-white.webp" width="200" alt="HAT board, front and back on a white background" /></a></td>
      <td align="center"><a href="docs/assets/boards/hub-white.webp"><img src="docs/assets/boards/hub-white.webp" width="200" alt="HUB board, three views on a white background" /></a></td>
      <td align="center"><a href="docs/assets/boards/imu-white.webp"><img src="docs/assets/boards/imu-white.webp" width="200" alt="IMU board on a white background" /></a></td>
      <td align="center"><a href="hardware/BANANA-POWER.en.md"><img src="docs/assets/boards/banana-white.png" width="200" alt="AMP2.0 banana power board / 香蕉取电板三视图 · ¥39" /></a></td>
    </tr>
  </tbody>
</table>

| Board | Purpose and configuration |
| --- | --- |
| **HAT** | Connects ZERO 3W and the servo bus; provides power, communication and audio peripherals. |
| **Torso IMU** | Body-orientation feedback. Assembled IMUs are preflashed with FT6; robot-specific calibration is still required. |
| **Power-distribution HUB** | Branches servo and power connections, with a 1000 µF buffer capacitor. Every HUB V3 connector uses AMP2.0. |
| **Banana power board** | **¥39 each**; dual banana contacts and right-angle AMP2.0 connector, with a matching premade cable to HUB V3. [Photos and wiring](hardware/BANANA-POWER.en.md). |

**Matching assembled boards and cables support plug-in assembly without soldering.** Use the assembled HAT / IMU / HUB V3, matching pre-made cables and banana power board as one configuration.

[Hardware and fabrication](hardware/README.en.md) · [Complete HUB V3 project](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2) · [DIY IMU firmware and flashing](hardware/IMU-FIRMWARE.en.md) · [IMU fabrication video](https://www.bilibili.com/video/BV1qapz6PERs/) · [Assembled HAT / IMU / HUB](https://item.taobao.com/item.htm?id=1095121548583)


---

## Chinese Robot Console and AI

The Robot Console connects and calibrates the physical duck, displays feedback, operates movements and maintains firmware. The current interface is Chinese; guides explain its actual button labels and workflow.

| Feature | Use |
| --- | --- |
| **Connection and calibration** | ZERO 3W image / hotspot setup, IP discovery, servo midpoint and direction, joint and IMU calibration. |
| **Motion and feedback** | Live 3D pose, joint / IMU feedback, physical gamepad and web controls. |
| **Camera and vision** | IMX219, local WebRTC video and on-demand image recognition. |
| **Chinese AI** | Doubao voice conversation, voices/personas and calls to existing movements. |
| **Maintenance** | Matching firmware upgrades, Wi-Fi management and device status. |

**Use the desktop console for calibration and upgrades.** After upgrading, open `http://<duck-IP>:8091` in a phone browser on the same network for controls, live video and AI. [Connection, networking, calibration and operation tutorial (中文)](https://kissqy.github.io/Microduck-kissqy/console-guide.html) · [Physical gamepad pairing illustration (中文)](https://kissqy.github.io/Microduck-kissqy/console-guide.html#gamepad-pairing)

[Online desktop console demo](https://kissqy.github.io/Microduck-kissqy/) · [V340 release notes and illustrated phone guide](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340)

<sub>The online demo uses simulated data. AI requires service credentials and connectivity from ZERO; it is not a local offline large language model.</sub>


---

## Train your own movements

**The separate reinforcement-learning Training Studio is for new movements and learning the training workflow.** Supplied models cover a normal build and everyday operation.

Choose tasks and recipes, manage training queues and reward curves, evaluate checkpoints in simulation, then export ONNX for physical validation. Establish the matching reference configuration before verifying one new variable at a time.

[Training Studio R1.5.27 overview](microduck-hd1910/training-console/README.en.md) · [User guide](microduck-hd1910/training-console/USER-GUIDE.en.md) · [Online training demo](https://kissqy.github.io/Microduck-kissqy/training/) · [Download Training Studio](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip)

<sub>A task or recipe does not prove that every movement has completed long training and hardware acceptance. See [model provenance and scope](microduck-hd1910/docs/MODEL-PROVENANCE.en.md).</sub>


---

## Usage and licensing

**Supported hardware: only the published HAT, IMU and HUB versions in this repository.** Other boards, servos or mechanical changes require compatibility checks.

No commercial organization has been authorized. For commercial use, [contact the author](docs/assets/purchase-wechat-qr.jpg) and follow the [component licenses](LICENSE).

- **Original software and trained policies:** original consoles, tools, documents and HD1910-trained weights expressly covered by the personal noncommercial terms are for personal learning, research and noncommercial use. Commercial / organizational use needs written authorization.
- **Original board designs:** the author's owned designs and engineering material are for personal noncommercial reproduction; commercial manufacture, sale or integration needs prior written authorization. See [board license](hardware/LICENSE).
- **Upstream and third-party material:** other components, including adaptation code already published by the author under Apache, retain their respective licenses. This page does not change them.

[Software and model rights](microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.en.md) · [Model provenance](microduck-hd1910/docs/MODEL-PROVENANCE.md) · [Personal noncommercial terms](microduck-hd1910/LICENSES/Personal-NonCommercial.txt) · [Third-party notices](microduck-hd1910/docs/THIRD-PARTY.en.md)

### Author notes and community

This is the author's personal replica and development project based on official Microduck, including AI-assisted programming. The resources aim to help you get your own duck moving. Stars, discussion and feedback are welcome. [Author learning journal](docs/AUTHOR-JOURNEY.en.md)

[FAQ](docs/MICRODUCK-FAQ.en.md) · [Historical issue / PR archive](docs/GitHub-Issues-PR-Archive-20261116.md)

<table align="center">
  <tr>
    <td align="center" valign="top" width="50%">
      <b>❤️ Support the author</b><br><br>
      <img width="180" alt="QR code to support the author" src="https://github.com/user-attachments/assets/49054608-65ba-41d6-b3f1-a97941976c4b" />
    </td>
    <td align="center" valign="top" width="50%">
      <b>💬 Contact the author</b><br><br>
      <a href="docs/assets/purchase-wechat-qr.jpg"><img width="220" alt="WeChat QR code to contact the author" src="docs/assets/purchase-wechat-qr.jpg" /></a><br>
      <sub>Scan in WeChat to contact the author.<br>Click the QR code for the original image.</sub>
    </td>
  </tr>
</table>

