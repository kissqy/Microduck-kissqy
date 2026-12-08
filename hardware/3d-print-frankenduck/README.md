**简体中文** | [English](README.en.md)

# 🖨️ 鸭子全套打印件 · 缝合怪版

**这套打印件结合了多位社区制作者的优化，以及 kissqy 在实际装配、运行和维护中做的修改，因此叫“缝合怪版”。** 这里提供作者整理的全套鸭子打印部件、参考摆盘与主要优化说明。

可直接下载下方文件自己打印。[联系作者了解打印件与配色](../../docs/assets/purchase-wechat-qr.jpg)。

换装 M4 补光鸭脸时，使用单独的头部升级包打印面板、灯镜座与上下头壳。 [MakerWorld 鸭脸打印配置](https://makerworld.com.cn/zh/models/3415902-ledya-lian-ji-cheng-tou-gai-da-yin-mo-xing#profileId-4046694) · [下载 M4 补光鸭脸打印包（RAR）](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v360/LED_DUCK_FACE._3D_Print.rar) · [查看摆盘与打印说明](https://kissqy.github.io/Microduck-kissqy/build/face.html#print)

**[MakerWorld 模型与打印配置](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-feng-he-guai-ban#profileId-3849553)**

**[⬇️ 下载完整打印包（RAR，15.34 MiB）](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/Microduck-Print-FrankenDuck-20261120.rar)** · [SHA256 校验](SHA256SUMS) · [包内文件清单](FILES.md) · [鸭子采购总清单](../../DUCK-SHOPPING-LIST.md) · [返回首页](../../README.md)

当前版本：**2026-11-20**。包内 **37 个 STL 文件 + 1 个 3MF 摆盘项目（5 盘）**，保留原文件名和摆盘；文件数量不等于装配数量。下载的是原始压缩包，模型与摆盘内容没有重新编辑。

**2026-10-21 更新：**

- **腿部支撑增加斜面**，装脚更顺手，减少安装时将脚掌撑开的情况。
- **取消左右腿外壳外侧沉孔**，保留螺丝孔周围的壁厚，降低跌落时螺丝孔断裂的风险。
- **在官方滑轮鞋基础上整合可替换脚掌结构**，方便换装脚掌与滑轮组件，无需拆卸舵机。

## 嵌入式合金鸭腿

这款鸭膝支撑搭配 **1 mm 铝合金嵌片**使用。将塑料支撑按 **100% 原尺寸**打印，把铝片的两个方孔对准打印件上的凸台，让铝片平贴在承托面上。

**[下载右膝塑料支撑（STL）](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/%E5%90%88%E9%87%91%E5%B5%8C%E5%85%A5%E5%BC%8F%E8%85%BF%E9%83%A8.stl)**

<p>
  <a href="previews/knee-inlay-assembly.jpg"><img src="previews/knee-inlay-assembly.jpg" width="47%" alt="装配后的右膝，灰色铝片贴在橙色打印支撑上"></a>
  <a href="previews/knee-inlay-insert.jpg"><img src="previews/knee-inlay-insert.jpg" width="47%" alt="铝合金嵌片的外形与两个方形定位孔"></a>
</p>

左图为装配效果，橙色是打印件。右图为单独的铝片。

## 这一版优化了什么

| 优化 | 装配和使用上的变化 |
| --- | --- |
| **打印方向** | 优化零件摆放方向，兼顾装配间隙、轴承承重与结构强度；自己打印时参考配套摆盘。 |
| **电池仓** | 加厚电池仓扣板。作者实测上百次电池拆装，卡扣未断；作者样机频繁摔倒测试中未因电池接触中断供电。 |
| **IMU 安装** | 配套作者的独立 IMU 安装方案，标定可参考作者数据；仍需完成本机舵机与 IMU 标定。 |
| **滑轮换装** | 无需拆装舵机，即可替换脚掌与滑轮套件。 |
| **头部散热** | 增加头部散热孔，帮助头部主控散热。 |
| **装配细节** | 优化胯部旋转组件、腿部安装、易断螺丝孔，以及大小摄像头的安装螺丝柱，并适配飞特全套方案。 |

滑轮使用 **623ZZ（内径 3 × 外径 10 × 厚 4 mm）**。[订单对应购买地址](https://item.taobao.com/item.htm?id=618009195719)，商品款式为 **“623 内3外10厚4”**，店铺为 **EVT进口轴承**。滑轮轴承按选配另购。

## 两种电池仓怎么选

文件均在压缩包的 `3D打印缝合怪版/stl模型/躯体部分/` 下：

| 版本 | 文件名 | 用途 |
| --- | --- | --- |
| **夹 HUB 板版** | `电池仓_加厚卡扣_HUB优化_IMU定位_香蕉板优化.stl` | 需要同时夹持 HUB 板时选择；加厚卡扣、HUB 优化与 IMU 定位结构；按需要选择。 |
| **官方式加厚卡扣版** | `电池仓_卡扣加厚.stl` | 沿用官方式电池仓结构，加厚卡扣部分；可用这份 STL 替换摆盘中的电池仓。 |

两者均配套 [本仓库 IMU](../README.md)；使用其他 IMU 时，按板形、尺寸与固定方式修改安装位。IMU 的烧录与接线见 [FT6 固件指南](../IMU-FIRMWARE.md)。

## 怎么使用打印包

1. 下载并解压 RAR。根目录里的 **`缝合怪摆盘.3mf`** 是参考摆盘，`stl模型/` 是分类后的单件模型。
2. 用 Bambu Studio 打开 3MF 项目。原项目记录为 **BambuStudio 02.08.02.61 / Bambu Lab P2S / 0.4 mm 喷嘴 / 0.20 mm Standard**；按自己的打印机、喷嘴和材料调整。
3. 选择所需电池仓版本；需要调整布局、数量或单独重打时，从对应分类导入 STL。
4. **第 5 盘名为 TPU，`TPU部分/` 包含 `左脚底.stl`、`右脚底.stl` 和 `滑轮.stl`。** 原项目保存的材料预设为 PLA，打印这盘前要切换为实际使用的 **TPU 材料配置**。

硬质零件按实际材料、机器和装配需要选择切片设置；摆盘保留作者的布置，不作为所有设备通用的打印参数。

## 原摆盘预览

下图直接取自原 3MF 项目的预览图。第 5 盘为 TPU 部分。

<table>
  <tr>
    <td align="center"><b>第 1 盘</b><br><img src="plate-1.png" width="240" alt="缝合怪版第1盘原摆盘预览"></td>
    <td align="center"><b>第 2 盘</b><br><img src="plate-2.png" width="240" alt="缝合怪版第2盘原摆盘预览"></td>
    <td align="center"><b>第 3 盘</b><br><img src="plate-3.png" width="240" alt="缝合怪版第3盘原摆盘预览"></td>
  </tr>
  <tr>
    <td align="center"><b>第 4 盘</b><br><img src="plate-4.png" width="240" alt="缝合怪版第4盘原摆盘预览"></td>
    <td align="center"><b>第 5 盘 · TPU</b><br><img src="plate-5.png" width="240" alt="缝合怪版第5盘TPU原摆盘预览"></td>
  </tr>
</table>

## 来源与整理

这套文件在官方 Microduck 结构的基础上，汇集多位社区制作者的优化，并结合 kissqy 的实机经验做组合和适配。感谢官方与社区原作者的贡献；各原作的权利与许可按原来源保留，kissqy 的新增修改遵循 [本项目分项许可](../../microduck-hd1910/LICENSE)。

包内文件路径、大小与 SHA256 见 [FILE-MANIFEST.json](FILE-MANIFEST.json)。


