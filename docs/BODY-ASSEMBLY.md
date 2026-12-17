**简体中文** | [English](BODY-ASSEMBLY.en.md)

# 躯干、双腿与头颈连接 · 装配图解

[在线查看对应装配章节](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#body-photos) · [头部内部安装五步实拍](HEAD-ASSEMBLY.md) · [3D 装配参考](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#assembly-3d)

舵机编号、回中后，断开外接电源并取下电池。按接口丝印和针号接线，不按线色判断。点图可放大。装配图经过精修，核对丝印、孔位和走线请点「对照实拍」。

## 髋部舵机与 HUB 分线

### 01 · 固定两只髋部舵机

把 10、20 号舵机并排装到金属板背面。两个舵盘从圆孔露出，中心螺丝朝外。

<a href="assets/body-assembly/torso-01-studio.webp"><img src="assets/body-assembly/torso-01-studio.webp" width="600" alt="固定两只髋部舵机" /></a>

对照图中下沿，先固定两角的螺丝。中间的长孔留给线束。

[对照实拍 ↗](assets/body-assembly/torso-01.webp?v=studio2)

### 02 · 翻到插座这一面

翻过金属板，找到每只舵机两侧的三针插座。两只舵机的输出轴在同一端。

<a href="assets/body-assembly/torso-02-studio.webp"><img src="assets/body-assembly/torso-02-studio.webp" width="600" alt="翻到插座这一面" /></a>

靠近长孔的是内侧插座，靠近板边的是外侧插座。

[对照实拍 ↗](assets/body-assembly/torso-02.webp?v=studio2)

### 03 · 把内侧两束线穿过长孔

每只舵机接两条三芯线。内侧两条穿到舵盘面，外侧两条留在插座面。

<a href="assets/body-assembly/torso-03-studio.webp"><img src="assets/body-assembly/torso-03-studio.webp" width="600" alt="把内侧两束线穿过长孔" /></a>

穿过去的两条线留给下一对腿部舵机，外侧两条接 HUB。

[对照实拍 ↗](assets/body-assembly/torso-03.webp?v=studio2)

### 04 · 接好 HUB 的四路总线

将两条外侧线接到 HUB，再接上通往躯干 IMU 和头颈的两条线。头颈线要能伸出上方开口。

<a href="assets/body-assembly/torso-04-studio.webp"><img src="assets/body-assembly/torso-04-studio.webp" width="600" alt="接好 HUB 的四路总线" /></a>

CN2–CN5 共用总线，按走线选择端口。另一面的 CN1 只接电源。

[对照实拍 ↗](assets/body-assembly/torso-04.webp?v=studio2)

### 05 · 翻转 HUB，先固定一端

把电容和四个总线插座朝下，CN1 朝上。HUB 跨在两只舵机上方，长边沿机身前后方向。

<a href="assets/body-assembly/torso-05-studio.webp"><img src="assets/body-assembly/torso-05-studio.webp" width="600" alt="翻转 HUB，先固定一端" /></a>

把 IMU 线从长孔穿出。先固定图中上方两颗螺丝，下方两孔留给电池仓支架。

[对照实拍 ↗](assets/body-assembly/torso-05.webp?v=studio2)

## 电池仓、IMU 与取电板

### 06 · 把 IMU 固定到电池仓背板

让独立 IMU 平贴背板，J1 三针插座朝上，靠近横向支架。对齐四角孔位后拧紧。

<a href="assets/body-assembly/torso-06-studio.webp"><img src="assets/body-assembly/torso-06-studio.webp" width="600" alt="把 IMU 固定到电池仓背板" /></a>

对照图中方向，五个焊孔在右侧。用 J1 的位置判断朝向。

[对照实拍 ↗](assets/body-assembly/torso-06.webp?v=studio2)

### 07 · 装上电池仓，连接香蕉取电板

把电池仓支架对准 HUB 预留的两孔并固定。将自锁开关香蕉板放入顶槽，用配套电源线接到 HUB V3 的 CN1。

<a href="assets/body-assembly/torso-07-studio.webp"><img src="assets/body-assembly/torso-07-studio.webp" width="600" alt="装上电池仓，连接香蕉取电板" /></a>

按实板丝印核对 CN1。1 脚留空，2 脚接 VIN，3 脚接 GND。

[对照实拍 ↗](assets/body-assembly/torso-07.webp?v=studio2)

### 08 · 翻回舵盘面，接上 IMU

将从长孔穿出的 IMU 线插入 J1。把先前穿过长孔的两条腿部线分到左右两侧。

<a href="assets/body-assembly/torso-08-studio.webp"><img src="assets/body-assembly/torso-08-studio.webp" width="600" alt="翻回舵盘面，接上 IMU" /></a>

中间一束接 IMU，两侧各留一个插头。线束绕开舵盘和电池滑槽。

[对照实拍 ↗](assets/body-assembly/torso-08.webp?v=studio2)

<details><summary>普通香蕉板（无开关）接法</summary>

**普通取电板与电池触点**

普通版用第 8 盘原版左右壳，省略键帽。把取电板装在电池仓顶部，双插针对准 NP-F550 触点。图示为装好后的状态。

<a href="assets/boards/banana-battery-front-white.jpg"><img src="assets/boards/banana-battery-front-white.jpg" width="460" alt="普通取电板与电池触点" /></a>

普通香蕉板由群友小鹏造旗舰原创。 [嘉立创 EDA 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [个人非商业复刻许可](https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/LICENSE)

**接好电源线，沿背板收纳余线**

用配套 AMP2.0 电源线接入 HUB V3 的 CN1。1 脚留空，2 脚接 VIN，3 脚接 GND。

<a href="assets/boards/banana-battery-rear-white.jpg"><img src="assets/boards/banana-battery-rear-white.jpg" width="460" alt="接好电源线，沿背板收纳余线" /></a>

按丝印核对极性，余线避开电池卡扣和舵机活动区。

</details>

## 键帽与躯干合壳

### 09 · 选配套的左壳和键帽

图中是圆形按键。对照左壳上的开孔，准备形状相同的 TPU 键帽。

<a href="assets/body-assembly/torso-09-studio.webp"><img src="assets/body-assembly/torso-09-studio.webp" width="600" alt="选配套的左壳和键帽" /></a>

圆形用第 10 盘，方形用第 7 盘，两种都配第 8 盘右壳。普通取电板用第 8 盘原版左右壳，跳过键帽，按第 11、13 步对位合壳。

[对照实拍 ↗](assets/body-assembly/torso-09.webp?v=studio2)

### 10 · 从左壳内侧装入键帽

把按压面从内侧推向壳外，让方形底边贴合内槽，中央凹口朝向开关。

<a href="assets/body-assembly/torso-10-studio.webp"><img src="assets/body-assembly/torso-10-studio.webp" width="600" alt="从左壳内侧装入键帽" /></a>

看图中右下角，底边要平放在槽内。翻到外侧，确认按压面能自由移动。

[对照实拍 ↗](assets/body-assembly/torso-10.webp?v=studio2)

### 11 · 对准两根香蕉插针

从电池仓内侧看，绿色取电板要落在定位槽里，两根金色插针分别从缺口伸入电池仓。

<a href="assets/body-assembly/torso-11-studio.webp"><img src="assets/body-assembly/torso-11-studio.webp" width="600" alt="对准两根香蕉插针" /></a>

确认两根插针都没有被壳边顶歪，电池滑入的位置没有线束。

[对照实拍 ↗](assets/body-assembly/torso-11.webp?v=studio2)

### 12 · 先扣上带按键的左壳

让键帽内侧凹口对准开关，再把左壳贴到总成上。电源线在壳内自然弯回 HUB。

<a href="assets/body-assembly/torso-12-studio.webp"><img src="assets/body-assembly/torso-12-studio.webp" width="600" alt="先扣上带按键的左壳" /></a>

把头颈线引出上方开口，确认键帽没有偏到开关旁边。

[对照实拍 ↗](assets/body-assembly/torso-12.webp?v=studio2)

### 13 · 合上右壳，检查接缝

把两侧壳体对齐后再固定。检查上方开口、两侧出线口和壳体接缝，确保没有夹线。

<a href="assets/body-assembly/torso-13-studio.webp"><img src="assets/body-assembly/torso-13-studio.webp" width="600" alt="合上右壳，检查接缝" /></a>

开关版在断电状态下按两次键帽，确认能锁定、释放，壳边不蹭键帽。

[对照实拍 ↗](assets/body-assembly/torso-13.webp?v=studio2)

## 髋部轴承与腿部舵机

### 14 · 把轴承装进两只髋部支架

把轴承平稳压入黑色支架的圆形座。左边看侧面，右边看正面。

<a href="assets/body-assembly/torso-14-studio.webp"><img src="assets/body-assembly/torso-14-studio.webp" width="600" alt="把轴承装进两只髋部支架" /></a>

从侧面看，轴承边缘应与座面平行。检查两只轴承都能顺畅转动。

[对照实拍 ↗](assets/body-assembly/torso-14.webp?v=studio2)

### 15 · 将两只支架固定到舵盘

轴承侧朝向金属板，支架对准左右舵盘。每侧用四颗螺丝固定，对角逐步拧紧。

<a href="assets/body-assembly/torso-15-studio.webp"><img src="assets/body-assembly/torso-15-studio.webp" width="600" alt="将两只支架固定到舵盘" /></a>

两侧腿部线从支架旁引出，留在外面，避开轴承和螺孔。

[对照实拍 ↗](assets/body-assembly/torso-15.webp?v=studio2)

### 16 · 先装一侧腿部舵机

对照图中空支架的孔位，将下一只舵机装到支架上。先对准中心孔，再固定两侧。

<a href="assets/body-assembly/torso-16-studio.webp"><img src="assets/body-assembly/torso-16-studio.webp" width="480" alt="先装一侧腿部舵机" /></a>

图中左侧已装，右侧留空作对照。实际左右按鸭子自身判断。

[对照实拍 ↗](assets/body-assembly/torso-16.webp?v=studio2)

### 17 · 装好另一侧，接上两条腿部线

两只舵机镜像安装。将第 03 步留下的两条线分别绕到同侧外边，插入外侧插座。

<a href="assets/body-assembly/torso-17-studio.webp"><img src="assets/body-assembly/torso-17-studio.webp" width="480" alt="装好另一侧，接上两条腿部线" /></a>

右腿 10 接 11，左腿 20 接 21。内侧两个插座留给后续腿部连接。

[对照实拍 ↗](assets/body-assembly/torso-17.webp?v=studio2)

### 18 · 翻到正面，核对两只舵盘

两只圆形舵盘都应朝向你，靠近上方的轴承。核对中心螺丝和两侧安装方向。

<a href="assets/body-assembly/torso-18-studio.webp"><img src="assets/body-assembly/torso-18-studio.webp" width="480" alt="翻到正面，核对两只舵盘" /></a>

盖板装上前，确认两侧线束都避开舵盘和支架的活动范围。

[对照实拍 ↗](assets/body-assembly/torso-18.webp?v=studio2)

### 19 · 装上两侧盖板

让舵盘从盖板圆孔露出，两侧各固定四角螺丝。保留上方伸出的头颈线。

<a href="assets/body-assembly/torso-19-studio.webp"><img src="assets/body-assembly/torso-19-studio.webp" width="480" alt="装上两侧盖板" /></a>

最后检查舵盘不蹭盖板、轴承转动顺畅、关节活动时线束不会绷紧。

[对照实拍 ↗](assets/body-assembly/torso-19.webp?v=studio2)

## 两条腿与躯干合装

先对照全腿实拍检查连接件和脚掌朝向。10、20 号舵机随躯干金属板一起装，11、21 号等髋部支架固定后再接，具体顺序见躯干装配图解。

<a href="assets/body-assembly/04-legs-body.jpg"><img src="assets/body-assembly/04-legs-body.jpg" width="680" alt="两条腿与躯干合装" /></a>

左右以鸭子自身为准：右腿 10–14，左腿 20–24。跨关节的线束保留活动余量，不要拉紧或夹在连接件之间。

## 连接头部与颈部，预留线束活动量

将头壳与白色颈部支架连接，核对连接件、轴承和螺丝位置。黑色总线线束从支架侧面引出，给转头和俯仰保留自然弯曲的余量。

<a href="assets/body-assembly/05-head-neck.jpg"><img src="assets/body-assembly/05-head-neck.jpg" width="480" alt="连接头部与颈部，预留线束活动量" /></a>

不要把余线夹在头壳开口与支架之间。本图为头颈连接参考，颈部总成仍需继续与躯干连接。

## 鸭脖集成板装配实拍

板卡固定在两只颈部舵机背面，线束从侧面的插座引出。

<a href="assets/boards/neck-integrated-white-20261207.jpg"><img src="assets/boards/neck-integrated-white-20261207.jpg" width="480" alt="鸭脖集成板装配实拍" /></a>

下排照片可放大查看插头朝向和固定位置。给线束留出自然的弯曲余量，转头、抬头时不易夹线。 [嘉立创 EDA 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2)

## 对照支路连接关系

| 支路 | 连接参考 |
| --- | --- |
| 头颈 | HAT → 34 → 33 → 32 → 31 → 30 → HUB |
| 右腿 | HUB → 10 → 11 → 12 → 13 → 14 |
| 左腿 | HUB → 20 → 21 → 22 → 23 → 24 |
| IMU | HUB → IMU 总线端子 J1 |

HUB 四个总线口电气共网，不把照片中的端口位置规定为固定支路。全黑线束按 GND、电源、DATA 信号核对，不按线色判断。

[HUB 硬件与取电说明](../hardware/README.md) · [返回复刻总教程](MICRODUCK-BUILD-GUIDE.md)
