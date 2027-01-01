<p align="center"><img src="docs/newyear-2027-en.svg" width="100%" alt="To our Microduck friends · Happy 2027! · May all your wishes come true!" /></p>

<!-- duck-king-video:start -->
<p align="center">
  <a href="https://www.bilibili.com/video/BV1kuyjzjEC1/"><img src="docs/assets/video-getting-started.en.svg" width="49%" alt="New to Microduck? Start here · Watch (Bilibili)" /></a>
  <a href="https://www.bilibili.com/video/BV1TY2wzHEgy/"><img src="docs/assets/video-assembly-calibration.en.svg" width="49%" alt="Assembly and calibration · Watch (Bilibili)" /></a>
</p>
<!-- duck-king-video:end -->

[简体中文](README.md) | **English** | [Русский](README.ru.md) · [Gitee repository](https://gitee.com/kissqy/microduck-kissqy)

<div align="center">

# 🦆 Microduck · Feetech HD1910 Replica

**Build a walking robot duck, try supplied movements, then explore Chinese AI and training.**

Radxa ZERO 3W · 15 × Feetech HD1910 · Matching HAT / IMU / HUB

**[▶️ Free exploration mode in action · Bilibili](https://www.bilibili.com/video/BV1h1k9z8E1G/)** · **[M4 face board and fill light](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=en)**

</div>

**Microduck-kissqy** is kissqy's personal Feetech HD1910 biped robot duck replica, based on [Pollen Robotics Microduck](https://github.com/pollen-robotics/microduck) **0.15.1**.

- **Building and operation:** system image, Chinese Robot Console, supplied ONNX motion policies, DIY HAT / torso IMU / HUB and HD1910-adapted 3D printing files (STL / 3MF).
- **Interaction and research:** Chinese AI voice, camera vision and action calls, plus a separate reinforcement-learning Training Studio.

[Real robots](#real-robot-videos-and-photos) · [Why kissqy](#why-choose-microduck-kissqy) · [Build](#build-your-duck) · [Downloads](#downloads-and-versions) · [Hardware / printing](#hardware-and-printing) · [M4 face board guide](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=en) · [Console / AI](#chinese-robot-console-and-ai) · [Training](#train-your-own-movements) · [Usage](#usage-and-licensing)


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

[Website home](https://kissqy.github.io/Microduck-kissqy/?lang=en) · [Shopping](https://kissqy.github.io/Microduck-kissqy/build/shopping.html) · [3D model](https://kissqy.github.io/Microduck-kissqy/build/model.html) · [Wiring](https://kissqy.github.io/Microduck-kissqy/build/wiring.html) · [Assembly](https://kissqy.github.io/Microduck-kissqy/build/assembly.html) · [Operation](https://kissqy.github.io/Microduck-kissqy/build/start.html) · [Training](https://kissqy.github.io/Microduck-kissqy/build/advanced.html)


---

### Phone console: outdoor play with AI on your phone

Use the same Wi-Fi or a phone hotspot and open the browser console. No extra app or running computer is needed. Enable mobile data when outdoors.

- **Phone controls:** walking, head movement, expressions, live video and system status.
- **AI outdoors:** voice chat and photo recognition, sharing settings, key and history with the desktop.
- **Find the IP:** read `kissqy current-IP` in Bluetooth without pairing, then enter the address in the browser.

R3 owners: upgrade through **System Maintenance**. For a new card, use the [R4 image](#downloads-and-versions).

[Download V490 console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [Baidu Drive · code emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) · [Phone setup](https://kissqy.github.io/Microduck-kissqy/build/start.html#mobile) · [AI activation](https://kissqy.github.io/Microduck-kissqy/build/start.html#ai-activation) · [V340 source](versions/v340/console/)

<table>
<tr>
<td width="50%" align="center" valign="middle">
<a href="https://kissqy.github.io/Microduck-kissqy/build/start.html#mobile"><img src="docs/assets/tutorials/mobile-console-v484-newyear.webp" width="280" alt="Actual kissqyduck phone console: camera, joystick, actions, AI and system tabs" /></a><br>
<sub>Actual phone console</sub>
</td>
<td width="50%" align="center" valign="middle">
<b>💬 WeChat community</b><br><br>
<a href="docs/assets/community-wechat-qr-source-group5-20270102.webp"><img src="docs/assets/community-wechat-qr-source-group5-20270102.webp" width="280" alt="Microduck WeChat Group 5 QR code" /></a><br>
<sub>Assembly, calibration and development<br>The Group 5 QR code is valid before January 9, 2027<br>Click for the original image</sub>
</td>
</tr>
</table>

### 🖨️ Complete optimized FrankenDuck print set

**December 25 update** The 3MF includes revised layouts and per-part slicing settings. Redesigned screw recesses on the aluminium-inlay legs (plate 11) help reduce cracking. The new skate frames (plate 4) are easier to swap with the ankle servos and upper mounts in place.

The Feetech HD1910 set includes 45 STLs and an 11-plate Bambu Studio project. Choose plate 2 for the M4 LED face or **plate 3 for the IMX219 face without LEDs**. Plate 3 retains the 45° flared ToF opening, M2 holes and updated eye mounts. Choose plate 7 for a square switch or plate 10 for a round one.

<p><a href="docs/assets/frankenduck-print/project-02.png"><img src="docs/assets/frankenduck-print/layout-02.webp" width="30%" alt="Plate 2 · LED face and lens holder"></a> <a href="docs/assets/frankenduck-print/project-08.png"><img src="docs/assets/frankenduck-print/layout-08.webp" width="30%" alt="Plate 8 · Upper head shell, body shells and battery holder"></a> <a href="docs/assets/frankenduck-print/project-09.png"><img src="docs/assets/frankenduck-print/layout-09.webp" width="30%" alt="Plate 9 · 90A TPU soles and wheels"></a></p>

From left to right: plate 2, LED face and lens holder · plate 8, head and body shells · plate 9, 90A TPU soles and wheels.

[Download the complete RAR](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/%E5%85%A8%E6%96%B0%E4%BC%98%E5%8C%96%E7%BC%9D%E5%90%88%E6%80%AA%E9%B8%AD%E9%B8%AD3D%E6%89%93%E5%8D%B012%E6%9C%8825%E6%97%A5.rar) · [MakerWorld print profile](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-quan-xin-you-hua-feng-he#profileId-4072396) · [Updates and layouts for all 11 plates](hardware/3d-print-frankenduck/README.en.md)

**[Download all 45 STEP files](https://codeload.github.com/kissqy/Microduck-kissqy/zip/f62b2f1306b1d4ed7c90fd606528a099fb0cb23a)** · [Browse parts and editing notes](hardware/3d-print-frankenduck/STP/README.en.md)

## Real-robot videos and photos

### 🎬 Real-robot videos

<!-- Nonbreaking spacer keeps GitHub video columns at a consistent minimum width. -->
<table>
<tr>
  <td width="360" valign="top"><video aria-label="Microduck sings with synchronized lights" src="https://github.com/user-attachments/assets/57a6f1cd-e506-4ce4-975e-0da16fe4e20b" controls></video><br>Microduck sings with synchronized lights</td>
  <td width="360" valign="top"><video aria-label="Microduck on roller skates" src="https://github.com/user-attachments/assets/e632c6ce-6776-480d-af0c-d7d860c76e9b" controls></video><br>Microduck on roller skates</td>
  <td width="360" valign="top"><video aria-label="Laser tracking" src="https://github.com/user-attachments/assets/7d3de91b-db72-484d-b417-99568fbe9a33" controls></video><br>Laser tracking</td>
      <td width="360" valign="top"><video aria-label="Free exploration" src="https://github.com/user-attachments/assets/faea869c-b8e3-4fc9-ad3b-96ac602b4937" controls></video><br>Free exploration</td>
      <td width="360" valign="top"><video aria-label="M4 face light" src="https://github.com/user-attachments/assets/28848904-d696-4fec-bedf-225c60e9df86" controls></video><br>M4 face light</td>
      <td width="360" valign="top"><video aria-label="Latching power switch demo" src="https://github.com/user-attachments/assets/c7b7b08a-c9b6-4a0a-bc03-21e8a450b3a7" controls></video><br>Latching power switch demo</td>
      <td width="360" valign="top"><video aria-label="Running duck" src="https://github.com/user-attachments/assets/8abb521b-f9b8-4ba3-8710-97dcf2b73a70" controls></video><br>Running duck</td>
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

[🎬 Watch all real-robot videos →](https://kissqy.github.io/Microduck-kissqy/?v=20261119-gallery#more-videos)

<p><b>📷 Microduck photo gallery</b> · <a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-gallery">11 photos · Browse the gallery →</a></p>

<table>
<tr>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-10"><img width="70" alt="Microduck standing on a play mat with its orange roller skates apart" src="docs/assets/showcase/roller-standing-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-11"><img width="70" alt="Microduck seated on the play mat with both front wheels facing the camera" src="docs/assets/showcase/roller-seated-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-08"><img width="70" alt="Microduck seated on a desk with its blue fill light and status LEDs on" src="docs/assets/showcase/night-seated-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-09"><img width="70" alt="Microduck standing on a desk, shining its blue fill light ahead" src="docs/assets/showcase/night-standing-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-04"><img width="70" alt="Microduck outdoor photo 4" src="docs/assets/showcase/outdoor-04-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-07"><img width="70" alt="Microduck outdoor photo 7" src="docs/assets/showcase/outdoor-07-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-03"><img width="70" alt="Microduck outdoor photo 3" src="docs/assets/showcase/outdoor-03-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-05"><img width="70" alt="Microduck outdoor photo 5" src="docs/assets/showcase/outdoor-05-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-02"><img width="70" alt="Microduck outdoor photo 2" src="docs/assets/showcase/outdoor-02-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-06"><img width="70" alt="Microduck outdoor photo 6" src="docs/assets/showcase/outdoor-06-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=en#photo-01"><img width="70" alt="Microduck outdoor photo 1" src="docs/assets/showcase/outdoor-01-thumb.webp" /></a></td>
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

**[Our advantages first, then what other repositories are missing →](https://kissqy.github.io/Microduck-kissqy/?lang=en#why-us)**

<sub>Comparison evidence cutoff: <b>2026-11-18</b>; reviewed public versions only.<br>[Text edition and evidence](docs/MICRODUCK-COMPARISON.en.md) · Official Microduck, Luwu XGO-Duck, AI-FanGe, fanhao375, OpenMicroDuck and this project.</sub>
<!-- replica-choice:end -->


---

## Downloads and versions


**Use the V490 desktop console and the R4 image. Existing R3 cards can upgrade in place.**

| Need | Direct entry |
| --- | --- |
| Robot console | [Download V490 console ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [Baidu Drive · code emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) |
| New TF card | [Download the R4 image](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [Baidu Drive · code k9wc](https://pan.baidu.com/s/1QfAkOznJJiBTF9Yud40Fdw?pwd=k9wc) · [Flashing guide](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=en#flash) |
| Update an existing R3 card | [Upgrade instructions](https://kissqy.github.io/Microduck-kissqy/build/start.html#firmware) |
| Train new movements | [Part 4: training, preview and source](https://kissqy.github.io/Microduck-kissqy/build/advanced.html) |

> [!NOTE]
> **Motion models trained by kissqy**
>
> You're welcome to use these models in your personal, noncommercial build. If you share them, credit kissqy and retain the repository link and license notices. Please do not claim renamed or repackaged weights as your own training.
>
> **We keep weight fingerprints to verify the origin of models trained by kissqy.** [Model use and licensing](microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.en.md)

**[V490 release notes](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490) · 1 Jan 2027 · ZERO application V198 · motion kernel V157**

Upgrade an existing R3 card in place. For a new card, flash R4 first. Extract V490 into a new folder and start it there. The full ZIP exceeds the V360 import limit.

[Technical guides](https://kissqy.github.io/Microduck-kissqy/topics/) · [Robot videos and photos](https://kissqy.github.io/Microduck-kissqy/gallery/)

## Hardware and printing

### 🔧 Robot boards

The author designed the HAT, IMU and HUB and tested them on the robot. **JLCPCB** handles SMT assembly. The hardware guide includes circuit designs, parts lists and build notes for the HAT, IMU and HUB.

<table width="100%">
  <tr>
    <td width="25%" align="center" valign="top"><strong>HAT</strong><br /><a href="docs/assets/boards/hat-white.webp"><img src="docs/assets/boards/hat-white.webp" width="200" alt="Front and back of the HAT" /></a></td>
    <td width="25%" align="center" valign="top"><strong>HUB</strong><br /><a href="docs/assets/boards/hub-white.webp"><img src="docs/assets/boards/hub-white.webp" width="200" alt="Three views of the HUB V3 distribution board" /></a></td>
    <td width="25%" align="center" valign="top"><strong>IMU</strong><br /><a href="docs/assets/boards/imu-white.webp"><img src="docs/assets/boards/imu-white.webp" width="200" alt="Torso IMU board" /></a></td>
    <td width="25%" align="center" valign="top"><strong>Banana power board</strong><br /><a href="hardware/BANANA-POWER.en.md"><img src="docs/assets/boards/banana-white.png" width="200" alt="Banana power board with two battery pins and a right-angle connector" /></a></td>
  </tr>
  <tr>
    <td width="25%" align="center" valign="top"><strong>Neck board</strong><br /><a href="docs/assets/boards/neck-integrated-white-20261207.jpg"><img src="docs/assets/boards/neck-integrated-white-20261207.jpg" width="200" alt="Neck board and its mounting position on the neck servos" /></a></td>
    <td width="25%" align="center" valign="top"><strong>Latching switch board</strong><br /><a href="docs/assets/boards/banana-switch-white.webp"><img src="docs/assets/boards/banana-switch-white.webp" width="200" alt="Latching pushbutton, connector and two banana pins on the switched power board" /></a></td>
    <td width="25%" align="center" valign="top"><strong>M4 LED face board</strong><br /><a href="docs/assets/boards/face-m4-both-white.webp"><img src="docs/assets/boards/face-m4-both-white.webp" width="200" alt="M4 LED face board, front and back" /></a></td>
    <td width="25%" align="center" valign="top"><strong>ToF R2 sensor</strong><br /><a href="docs/assets/boards/tof-r2-both-white.webp"><img src="docs/assets/boards/tof-r2-both-white.webp" width="200" alt="Standalone ToF R2, sensor on the front and four-pin socket on the back" /></a></td>
  </tr>
</table>

| Board | Purpose and configuration |
| --- | --- |
| **HAT** | Connects the ZERO 3W to the servo bus and provides power, communication and audio connections. [Connector pinout](https://kissqy.github.io/Microduck-kissqy/build/wiring.html#hat-wiring) |
| **HUB V3 distribution board** | Distributes battery power and the servo bus through AMP2.0 connectors, with a 1000 µF buffer capacitor. |
| **Torso IMU** | Measures body orientation. The assembled board comes with FT6 and can use the author’s calibration when fitted to the project’s printed battery bay. |
| **Banana power board** | Two banana pins draw power from the NP-F550 battery. The matching AMP2.0 cable plugs directly into HUB V3 without soldering. [Photos and wiring](hardware/BANANA-POWER.en.md) · [Schematic and PCB](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) |
| **Neck integration board** | Mounts behind the two neck servos and routes the cables out to the side to keep them clear when the head turns or tilts. The design draws on [lxm’s neck servo interconnect](https://github.com/lxm/microduck-maker/tree/main/tools/neck-interconnect). [Installation photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#neck-board) · [R6 EDA project](hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2) |
| **Latching-switch power board** | Switches robot power with the battery in place. Two banana pins draw power from the NP-F550. Press the latching button once for power and again to disconnect it. [Watch the switch demo](https://kissqy.github.io/Microduck-kissqy/build/face.html#banana-switch-demo). |
| **M4 LED face board** | The seven-color fill light has adjustable brightness. Status LEDs show battery level, connectivity, controller status and video transmission. The front ToF sensor measures distance ahead and the rear IMU senses head motion. One four-pin cable connects the board to the existing HAT. [Face board guide and installation photos](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=en#board) |
| **Standalone ToF R2** | Adds **8×8 depth sensing** to the standard face. The VL53L5CX measures distance in 64 zones, so the duck can tell where an obstacle is and how far away it is. The four-wire cable plugs straight into HAT J5. **No soldering required.** |

**Matching assembled boards and cables support plug-in assembly without soldering.** Use the assembled HAT / IMU / HUB V3, matching pre-made cables and banana power board as one configuration.

[Hardware and fabrication](hardware/README.en.md) · [Complete HUB V3 project](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2) · [DIY IMU firmware and flashing](hardware/IMU-FIRMWARE.en.md) · [IMU fabrication video](https://www.bilibili.com/video/BV1qapz6PERs/)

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

**Use the desktop console for calibration and upgrades.** After upgrading, open `http://<duck-IP>:8091` in a phone browser on the same network for controls, live video and AI. [Connection, networking, calibration and operation tutorial (中文)](https://kissqy.github.io/Microduck-kissqy/build/start.html#downloads) · [Gamepad pairing and controls (V365, Chinese)](https://kissqy.github.io/Microduck-kissqy/build/start.html#gamepad-pairing)

[Robot operation guide](https://kissqy.github.io/Microduck-kissqy/build/start.html) · [V340 release notes and illustrated phone guide](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) · [Latest release notes](https://github.com/kissqy/Microduck-kissqy/releases/latest)

<sub>The training preview uses simulated data. AI requires service credentials and connectivity from ZERO; it is not a local offline large language model.</sub>


---

## Train your own movements

**The separate reinforcement-learning Training Studio is for new movements and learning the training workflow.** Supplied models cover a normal build and everyday operation.

Choose tasks and recipes, manage training queues and reward curves, evaluate checkpoints in simulation, then export ONNX for physical validation. Establish the matching reference configuration before verifying one new variable at a time.

[Training Studio R1.5.27 overview](microduck-hd1910/training-console/README.en.md) · [User guide](microduck-hd1910/training-console/USER-GUIDE.en.md) · [Online training demo](https://kissqy.github.io/Microduck-kissqy/build/advanced.html#training-console) · [Download Training Studio](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip)

<sub>A task or recipe does not prove that every movement has completed long training and hardware acceptance. See [model provenance and scope](microduck-hd1910/docs/MODEL-PROVENANCE.en.md).</sub>


---

## Usage and licensing

**Compatibility with hardware outside this repository’s designs is not guaranteed.** Use the published HAT, IMU and HUB versions as a reference. Check compatibility if you change the boards, servos or mechanical design.

No commercial organization has been authorized. For commercial use, [contact the author](docs/assets/purchase-wechat-qr.jpg) and follow the [component licenses](LICENSE).

- **Original software and trained policies:** original consoles, tools, documents and HD1910-trained weights expressly covered by the personal noncommercial terms are for personal learning, research and noncommercial use. Commercial / organizational use needs written authorization.
- **Original board designs:** the author's owned designs and engineering material are for personal noncommercial reproduction; commercial manufacture, sale or integration needs prior written authorization. See [board license](hardware/LICENSE).
- **Upstream and third-party material:** other components, including adaptation code already published by the author under Apache, retain their respective licenses. This page does not change them.

[Software and model rights](microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.en.md) · [Model provenance](microduck-hd1910/docs/MODEL-PROVENANCE.md) · [Personal noncommercial terms](microduck-hd1910/LICENSES/Personal-NonCommercial.txt) · [Third-party notices](microduck-hd1910/docs/THIRD-PARTY.en.md)

### Author notes and community

This is the author's personal replica and development project based on official Microduck, including AI-assisted programming. The resources aim to help you get your own duck moving. Stars, discussion and feedback are welcome. [Author learning journal](docs/AUTHOR-JOURNEY.en.md)

[FAQ](docs/MICRODUCK-FAQ.en.md) · [Historical issue / PR archive](docs/GitHub-Issues-PR-Archive-20261116.md)

<a id="feetech-certificate"></a>
<table align="center">
  <thead>
    <tr>
      <th align="center" width="33%">❤️ Support the author</th>
      <th align="center" width="33%">💬 Contact the author</th>
      <th align="center" width="33%">📜 Feetech guest blogger certificate</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td align="center" valign="middle"><a href="https://github.com/user-attachments/assets/49054608-65ba-41d6-b3f1-a97941976c4b"><img src="https://github.com/user-attachments/assets/49054608-65ba-41d6-b3f1-a97941976c4b" width="180" alt="QR code to support the author" /></a></td>
      <td align="center" valign="middle"><a href="docs/assets/purchase-wechat-qr.jpg"><img src="docs/assets/purchase-wechat-qr.jpg" width="166" alt="WeChat QR code to contact the author" /></a></td>
      <td align="center" valign="middle"><a href="docs/assets/feetech-kissqy-certificate.webp"><img src="docs/assets/feetech-kissqy-certificate.webp" width="169" alt="Feetech certificate naming kissqy, the author of Microduck-kissqy, as a guest blogger" /></a></td>
    </tr>
  </tbody>
</table>
<p align="center"><sub>Click any image to view it at full size</sub></p>
