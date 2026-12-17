**简体中文** | [English](HEAD-ASSEMBLY.en.md)

# 头部安装与接线 · 五步实拍

适用于第 3 盘的无 LED 鸭脸、IMX219 摄像头和独立 ToF R2 小板。请先断电再装配。接口和线序请对照实板丝印与下方接线图。

[在线查看五步实拍](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [打开头颈 3D 参考](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?part=head#assembly-3d)

[打印包选件 · 无 LED 鸭脸选第 3 盘，M4 头部件选第 1、2、8 盘](../hardware/3d-print-frankenduck/README.md)

[含集成脸板安装教程 · 六步实拍](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)

## 01 · 固定独立 ToF R2

将鸭脸内侧朝上，长直边朝左。让测距面朝向小窗口，白色 4P 插座朝右，用上下两颗螺丝固定小板。

<a href="assets/head-assembly/01-tof-r2-white.webp"><img src="assets/head-assembly/01-tof-r2-white.webp" width="480" alt="固定独立 ToF R2" /></a>

从正面确认测距窗口没有被面板挡住。

## 02A · 安装 IMX219 摄像头

把镜头对准中央圆孔，背面 IMX219 字样朝上。让金色排线从下方两根立柱之间引出，再固定摄像头四角。

<a href="assets/head-assembly/02a-imx219-white.webp"><img src="assets/head-assembly/02a-imx219-white.webp" width="480" alt="安装 IMX219 摄像头" /></a>

从正面检查镜头是否居中，再看排线有没有被板角压住。

## 02B · 接好排线和四芯线

将右下方 ZERO 3W 的 TF 卡槽面朝上，打开 CSI 锁扣。让排线末端的金手指朝上（背离主板），平直插到底后扣紧。用配套四芯线将 ToF 小板接到右上方 HAT 的 J5。

<a href="assets/head-assembly/02b-csi-tof-white.webp"><img src="assets/head-assembly/02b-csi-tof-white.webp" width="480" alt="接好排线和四芯线" /></a>

图中已高亮金手指。插到底后，大部分金属触点会被插座遮住。两条线都接好后再叠板。

## 03A · 把 ZERO 固定到鸭脸

让排线自然弯回摄像头与 ZERO 之间。按图将 40 针排针放在上沿，USB-C 接口朝下，对准四根立柱并固定主板。

<a href="assets/head-assembly/03a-zero-mount-white.webp"><img src="assets/head-assembly/03a-zero-mount-white.webp" width="480" alt="把 ZERO 固定到鸭脸" /></a>

四芯线从鸭脸内侧绕出，经过 USB-C 口下方，另一端仍接在 HAT 上。

## 03A · 侧视 · 检查摄像头排线

扶住 ZERO，让金色排线在摄像头与主板之间自然弯回。拧紧螺丝前，从侧面确认排线没有被立柱或板边夹住。

<a href="assets/head-assembly/03-zero-clearance.jpg"><img src="assets/head-assembly/03-zero-clearance.jpg" width="480" alt="检查摄像头排线" /></a>

图中彩线属于旧版 ToF，ToF R2 的接法见 02B。

[查看原始实拍](assets/head-assembly/originals/03-zero-clearance.jpg)

## 03B · 对齐排针，叠装 HAT

将 HAT 在桌面上旋转 180°，让双排焊点朝上沿，白色 J13 插座在左。核对 1 脚，把背面的 J4 排母对准 ZERO 的两排针脚，两端均匀按下。

<a href="assets/head-assembly/03b-hat-stack-white.webp"><img src="assets/head-assembly/03b-hat-stack-white.webp" width="480" alt="对齐排针，叠装 HAT" /></a>

从侧面看两块板应平行，四芯线在板边自然弯回，不能夹在板间。

## 04 · 核对 ToF 接口，接上喇叭

确认四芯 ToF 线已接到 HAT J5，再将喇叭线插入 HAT J1。旁边的 J2 和 J9 是麦克风接口。

<a href="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched"><img src="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched" width="480" alt="核对 ToF 接口，接上喇叭" /></a>

按实板丝印核对接口。下方有 HAT 接口图和针序表。

## 05 · 装入头壳，整理并固定线束

将叠装好的 ZERO／HAT 和喇叭装入头部，余线收进两侧空隙，参照照片固定。给舵机、嘴部活动和开盖留出余量。

<a href="assets/head-assembly/05-head-overview.jpg"><img src="assets/head-assembly/05-head-overview.jpg" width="480" alt="装入头壳，整理并固定线束" /></a>

合盖前检查：排线不卡立柱，线束不碰活动件，插头未被拉扯。

## ToF 与喇叭针序

HAT Rev.A · AMP2.0。元件面朝上，40 针双排孔在上。下表按 J5 从上往下排列，按针号与两端的信号名接线。

<a href="assets/hat-reva-amp20-tof-pinout.webp"><img src="assets/hat-reva-amp20-tof-pinout.webp" width="480" alt="HAT 接口位置与 ToF 线序，J5 从上往下为 ④ 到 ①" /></a>

| J5 针号 | HAT 信号 | 焊线版 ToF 焊孔 |
| --- | --- | --- |
| 4 | SCL | SCL |
| 3 | SDA | SDA |
| 2 | 3.3 V | VIN |
| 1 | GND | GND |

第 01 步的 ToF R2 用配套四芯线直插 HAT J5（SH1.0 / 4P），免焊。J5 也可接 M4 鸭脸集成板。仅焊线版模块需要按表中焊孔名接线，INT、LPn 留空。

喇叭接 J1（HP1.25 / 2P）。① SPK_R_P（＋），② SPK_R_N（−）。② 是喇叭差分输出，勿接 GND。J2 接左麦克风，J9 接右麦克风。

[HAT 接口与接线实拍](../hardware/AMP2.0-VERSION.md#tof-与喇叭实拍接线) · [返回复刻总教程](MICRODUCK-BUILD-GUIDE.md)
