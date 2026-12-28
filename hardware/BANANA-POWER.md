**简体中文** | [English](BANANA-POWER.en.md) | [Русский](BANANA-POWER.ru.md)

# 香蕉取电板 · AMP2.0

无开关款香蕉取电板 **¥39／块**，AMP2.0 卧式接口，配套成品线直插 HUB V3，免焊装配。

该板由群友 小鹏造旗舰 原创 感谢群友无私奉献

[下载嘉立创 EDA 专业版工程（原理图与 PCB）](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [个人非商业复刻许可](LICENSE)

个人可下载、修改并自行复刻，免费分享工程时须依许可保留署名和许可说明。使用本工程做板销售、随套件销售或用于其他商业及组织用途，须事先取得项目维护者 kissqy 的书面授权。

![AMP2.0 banana power board](../docs/assets/boards/banana-white.png)

## 安装与接线图解

> [!WARNING]
> **使用香蕉板前请先安装到3D打印电池背板上**<br>
> 否则可能接反电池正负极，烧坏主板。

<a href="../docs/assets/tutorials/banana-board-battery-backplate.webp"><img src="../docs/assets/tutorials/banana-board-battery-backplate.webp" width="420" alt="香蕉板已固定在白色 3D 打印电池背板上，插座两侧标有 GND 和 BAT+" /></a>

将香蕉板固定在背板顶部，给白色卧式插口留出插线空间。核对板上的 GND（负极）、BAT+（正极）与电池极性一致后，再将两根金色香蕉插针插入 NP-F550 电池触点。

配套成品电源线连接 HUB V3 的 CN1：VIN → 2 脚，GND → 3 脚，1 脚 NC 留空。按实板丝印及导通关系核对，不凭全黑线束的颜色判断；三针外壳不代表接入舵机 DATA。

| 电池触点端 | 插线与背面安装 |
| --- | --- |
| ![Battery contacts](../docs/assets/boards/banana-battery-front-white.jpg) | ![Installed wiring](../docs/assets/boards/banana-battery-rear-white.jpg) |

[3D assembly](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?component=hub#assembly-3d) · [Shopping list](../DUCK-SHOPPING-LIST.md)

3D 板卡根据实拍与已记录板框尺寸自行建模，用于装配展示，不作为加工图。
