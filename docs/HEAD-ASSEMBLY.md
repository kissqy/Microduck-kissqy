**简体中文** | [English](HEAD-ASSEMBLY.en.md)

# 头部安装与接线 · 五步实拍

从鸭脸内侧开始，按 **ToF → IMX219 → ZERO 3W → HAT → 整理线束** 的顺序完成。断电后装配；鸭脸打印件需与实际 IMX219 摄像头版本对应。

[在线查看五步实拍](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [打开头颈 3D 参考](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?part=head#assembly-3d)

[M4 补光鸭脸打印包与摆盘](https://kissqy.github.io/Microduck-kissqy/build/face.html#print)

[含集成脸板安装教程 · 六步实拍](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)

## 01 · 先固定 ToF 模块

将 ToF 固定在鸭脸内侧的小板安装位，四根线从侧面引出，给摄像头和上层板卡留出空间。

<a href="assets/head-assembly/01-tof-mount.jpg"><img src="assets/head-assembly/01-tof-mount.jpg" width="480" alt="先固定 ToF 模块" /></a>

按这张模块实拍的朝向，四个接线焊孔自上而下是 VIN、GND、SCL、SDA。

## 02 · 安装 IMX219 与摄像头排线

摄像头对准鸭脸开孔，按四角安装位固定。将摄像头排线接到 ZERO 的 CSI 接口，确认插入到位、锁扣扣好。

<a href="assets/head-assembly/02-camera-ribbon.jpg"><img src="assets/head-assembly/02-camera-ribbon.jpg" width="480" alt="安装 IMX219 与摄像头排线" /></a>

先选与摄像头版本对应的鸭脸打印件；排线接触面按实际接口确认。

## 03 · 固定 ZERO，留出排线弯曲空间

将 ZERO 装到鸭脸立柱上，参照侧视图检查摄像头与主控之间的间距。排线沿空隙自然折回，避开螺丝和立柱。

<a href="assets/head-assembly/03-zero-clearance.jpg"><img src="assets/head-assembly/03-zero-clearance.jpg" width="480" alt="固定 ZERO，留出排线弯曲空间" /></a>

排线不绷紧、不折成死角；核对 40 针排针与 HAT 配对座的朝向。

## 04 · 连接 HAT 的 ToF 与喇叭

四芯 ToF 线束接 HAT J5，喇叭线接 J1。J2、J9 为麦克风接口；外围接好后，再核对 HAT 与 ZERO 的配对朝向。

<a href="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched"><img src="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched" width="480" alt="连接 HAT 的 ToF 与喇叭" /></a>

按接口编号和信号名核对线序；ToF 与喇叭的完整针序见下方。

## 05 · 装入头壳，整理并固定线束

将叠装好的 ZERO／HAT 和喇叭装入头部，余线收进两侧空隙，参照照片固定。给舵机、嘴部活动和开盖留出余量。

<a href="assets/head-assembly/05-head-overview.jpg"><img src="assets/head-assembly/05-head-overview.jpg" width="480" alt="装入头壳，整理并固定线束" /></a>

合盖前检查：排线不卡立柱，线束不碰活动件，插头未被拉扯。

## ToF 与喇叭针序

HAT Rev.A · AMP2.0。元件面朝上，40 针双排孔在上。下表按 J5 从上往下排列，按针号与两端的信号名接线。

<a href="assets/hat-reva-amp20-tof-pinout.webp"><img src="assets/hat-reva-amp20-tof-pinout.webp" width="480" alt="HAT 接口位置与 ToF 线序，J5 从上往下为 ④ 到 ①" /></a>

| J5 针号 | HAT 信号 | ToF 模块焊孔 |
| --- | --- | --- |
| 4 | SCL | SCL |
| 3 | SDA | SDA |
| 2 | 3.3 V | VIN |
| 1 | GND | GND |

J5（SH1.0 / 4P）可接独立 ToF 模块或鸭脸集成板。图示独立模块的 INT、LPn 留空。

喇叭接 J1（HP1.25 / 2P）。① SPK_R_P（＋），② SPK_R_N（−）。② 是喇叭差分输出，勿接 GND。J2 接左麦克风，J9 接右麦克风。

[HAT 接口与接线实拍](../hardware/AMP2.0-VERSION.md#tof-与喇叭实拍接线) · [返回复刻总教程](MICRODUCK-BUILD-GUIDE.md)
