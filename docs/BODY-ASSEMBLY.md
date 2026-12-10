**简体中文** | [English](BODY-ASSEMBLY.en.md)

# 躯干、双腿与头颈连接 · 装配实拍

这组实拍补齐 **HUB 四路分线 → 躯干预接线 → 电池仓与 IMU 固定 → 双腿合装 → 头颈连接**。断电后装配，按接口信号与实际安装位核对。

[在线查看对应装配章节](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#body-photos) · [头部内部安装五步实拍](HEAD-ASSEMBLY.md) · [3D 装配参考](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#assembly-3d)

## 01 · 先接好 HUB 四路分线

将四组三芯线束接入 HUB，插头插到底。四路总线分别用于头颈、左腿、右腿和 IMU，按实际装配位置安排线长。

<a href="assets/body-assembly/01-hub-harness.jpg"><img src="assets/body-assembly/01-hub-harness.jpg" width="480" alt="先接好 HUB 四路分线" /></a>

四个总线口电气共网，不限定哪一个口接哪条支路。全黑线束按 GND、电源、DATA 信号核对，不凭线色判断。

## 02 · 躯干总成预接线，先留出各支路

参照实拍将 HUB、躯干舵机和 IMU 支路预先接好，先把线束从支架空隙中引出，再装电池仓，避免固定后难以穿线。

<a href="assets/body-assembly/02-body-prewire.jpg"><img src="assets/body-assembly/02-body-prewire.jpg" width="480" alt="躯干总成预接线，先留出各支路" /></a>

这张图是预接线阶段：IMU 暂未固定，下一步要装到电池仓定位位，不能悬空运行。

## 03 · 固定电池仓与 IMU，收好余线

将电池仓装到躯干总成，把 IMU 贴合固定在背板定位位，保持规定的安装方向。线束沿两侧收纳，给电池滑入和卡扣动作留出空间。

<a href="assets/body-assembly/03-imu-holder.jpg"><img src="assets/body-assembly/03-imu-holder.jpg" width="480" alt="固定电池仓与 IMU，收好余线" /></a>

板卡与插头固定后再整理余线，避开舵机、轴承和连接件的活动区；IMU 的朝向与 3D 装配说明一致。

## 04 · 插入香蕉取电板，核对电池触点

将双香蕉插针插入 NP-F550 电池触点，取电板位于电池仓顶部。新版香蕉取电板 ¥39，白色 AMP2.0 卧式插口留出插线空间。

<a href="assets/boards/banana-battery-front-white.jpg"><img src="assets/boards/banana-battery-front-white.jpg" width="480" alt="插入香蕉取电板，核对电池触点" /></a>

该板由群友 小鹏造旗舰 原创 感谢群友无私奉献 [嘉立创 EDA 工程](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [个人非商业复刻许可](https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/LICENSE)

## 05 · 接好电源线，沿背板收纳余线

香蕉板的 AMP2.0 配套电源线接入 HUB V3 CN1：VIN 对应 2 脚，GND 对应 3 脚，1 脚 NC 留空。对照背面实拍整理线束。

<a href="assets/boards/banana-battery-rear-white.jpg"><img src="assets/boards/banana-battery-rear-white.jpg" width="680" alt="接好电源线，沿背板收纳余线" /></a>

全黑线束按信号与实板丝印核对；电源插头的第三位置不接 DATA。余线避开电池卡扣和舵机活动区。

## 06 · 两条腿与躯干合装

两腿分别装好后，与躯干总成连接。对照实拍检查白色连接件、金属支撑板和脚掌朝向，再核对各关节的位置与编号。

<a href="assets/body-assembly/04-legs-body.jpg"><img src="assets/body-assembly/04-legs-body.jpg" width="680" alt="两条腿与躯干合装" /></a>

左右以鸭子自身为准：右腿 10–14，左腿 20–24。跨关节的线束保留活动余量，不要拉紧或夹在连接件之间。

## 07 · 连接头部与颈部，预留线束活动量

将头壳与白色颈部支架连接，核对连接件、轴承和螺丝位置。黑色总线线束从支架侧面引出，给转头和俯仰保留自然弯曲的余量。

<a href="assets/body-assembly/05-head-neck.jpg"><img src="assets/body-assembly/05-head-neck.jpg" width="480" alt="连接头部与颈部，预留线束活动量" /></a>

不要把余线夹在头壳开口与支架之间。本图为头颈连接参考，颈部总成仍需继续与躯干连接。

## 08 · 鸭脖集成板装配实拍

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
