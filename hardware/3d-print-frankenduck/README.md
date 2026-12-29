**简体中文** | [English](README.en.md) | [Русский](README.ru.md)

# 鸭子全套打印件 · 全新优化缝合怪版

**[下载完整打印包（RAR，19.34 MiB）](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/%E5%85%A8%E6%96%B0%E4%BC%98%E5%8C%96%E7%BC%9D%E5%90%88%E6%80%AA%E9%B8%AD%E9%B8%AD3D%E6%89%93%E5%8D%B012%E6%9C%8825%E6%97%A5.rar)** · [MakerWorld 打印配置](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-quan-xin-you-hua-feng-he#profileId-4072396) · [文件清单](FILES.md) · [SHA-256 校验](SHA256SUMS)

**[下载全套 STP（45 件）](https://codeload.github.com/kissqy/Microduck-kissqy/zip/f62b2f1306b1d4ed7c90fd606528a099fb0cb23a)** · [按部位下载与编辑说明](STP/README.md)

由 12 月 25 日版 STL 转换，适合测量、开孔和切槽。原始草图与参数未保留。

**2026 年 12 月 25 日更新**

- **摆盘参数**　调整了零件的摆放位置和切片参数。用 Bambu Studio 打开随包的 3MF 即可保留这些设置。
- **合金鸭腿**　第 11 盘改进了螺丝沉孔，降低孔边开裂的风险。
- **快换滑轮鞋**　第 4 盘的新版轮架更容易拆装。换鞋时保留脚踝舵机和橙色上座，只需松开每只脚底的一颗固定螺丝和卡扣。[查看换装图解](https://kissqy.github.io/Microduck-kissqy/build/roller.html)

压缩包内含 **45 个 STL 和 1 个 11 盘 3MF 工程**。推荐打开 `全新优化版缝合怪摆盘.3mf`，按下面的配置选择需要打印的零件。补打模型可在 `STL文件/` 中按名称查找。

## 各部位怎么选

| 部位 | 改动与选件 |
| --- | --- |
| 鸭脸与眼睛 | 无 LED 的 IMX219 面板适配 M2 螺丝孔和第 1 盘的新鸭眼。M4 带灯面板单独摆盘。M4 的灯镜座可单独平放打印，从面板内侧装入。两款面板的 ToF 开窗均向外扩，减少侧壁对测距视野的遮挡。 |
| 上下头盖 | 上壳重新布置散热格栅，尾部加筋并留出指示灯导光孔。下壳也增加通风格栅。单独升级 M4 头部时，只需选第 1 盘的下壳、第 2 盘两件和第 8 盘的上壳。 |
| 电池仓与自锁开关 | 通用电池仓和右壳集中在第 8 盘。左壳按实物选一种：原版（第 8 盘）、方形自锁（第 7 盘）或圆形自锁（第 10 盘）。两种开关左壳各配同盘键帽。 |
| 胯部与腿部 | 胯部旋转件和固定片独立摆盘，保留设计厚度及打印方向。普通左右膝支撑在第 8 盘。使用 1 mm 铝合金嵌片时，改选第 11 盘的两件嵌腿。 |
| 脚掌与滑轮 | 脚掌、左右轮架及柔性接触面分盘，硬质轮架配 90A TPU 滑轮，普通脚配 90A TPU 脚底。滑轮轴承为 623ZZ（3 × 10 × 4 mm）。 |

<a id="十盘怎么选"></a>

## 十一盘怎么选

点击盘号放大查看。以下 11 盘的预览均来自 12 月 25 日版 3MF 工程。

| 盘 | 零件 | 选择与打印要点 |
| --- | --- | --- |
| [01](../../docs/assets/frankenduck-print/project-01.png) | 通用件与头盖下壳 | 头盖下壳、嘴巴、新眼睛、左右脚和脚掌。沿用工程摆放方向。 |
| [02](../../docs/assets/frankenduck-print/project-02.png) | 带灯鸭脸与灯镜座 | 本盘打印带灯鸭脸和灯镜座。[升级 M4 头部的四件打印件](https://kissqy.github.io/Microduck-kissqy/build/face.html#print)还包括第 1 盘的下壳和第 8 盘的上壳。 |
| [03](../../docs/assets/frankenduck-print/project-03.png) | 无 LED 鸭脸（IMX219） | ToF 开窗外扩 45°，搭配第 1 盘的新鸭眼。与第 2 盘按实际脸板二选一。 |
| [04](../../docs/assets/frankenduck-print/project-04.png) | 可换滑轮鞋支架 | 左右滑轮支架各一件。配第 9 盘的四个滑轮及 623ZZ 轴承，可直接换鞋。 |
| [05](../../docs/assets/frankenduck-print/project-05.png) | 胯部旋转件与固定片 | 左右胯旋转件和固定片。按工程说明选黑色，保持摆放方向和厚度。 |
| [06](../../docs/assets/frankenduck-print/project-06.png) | 躯干台与腿固定片 | 躯干台、左右腿固定片。作者建议这三件使用 1 mm 厚铝合金件。 |
| [07](../../docs/assets/frankenduck-print/project-07.png) | 方形自锁开关左壳 | 方形开关左壳与方形键帽成对使用，搭配第 8 盘原版右壳。 |
| [08](../../docs/assets/frankenduck-print/project-08.png) | 通用结构与电池仓 | 头盖上壳、头部集成盖、电池仓、原版左右壳、普通左右膝支撑及胯颈结构。保留工程摆放方向。 |
| [09](../../docs/assets/frankenduck-print/project-09.png) | 90A TPU 脚底与滑轮 | 左右脚底各一件、滑轮四件。用 90A TPU 打印防滑接触面，按所选脚型取件。 |
| [10](../../docs/assets/frankenduck-print/project-10.png) | 圆形自锁开关左壳 | 圆形开关左壳与圆形键帽成对使用，搭配第 8 盘原版右壳。 |
| [11](../../docs/assets/frankenduck-print/project-11.png) | 铝合金嵌入式鸭腿 | 配 1 mm 铝合金嵌片，替换第 8 盘的普通左右膝支撑。 |

[![12 月 25 日版 3MF 第 1 至 11 盘总览](../../docs/assets/frankenduck-print/plates-overview.webp)](../../docs/assets/frankenduck-print/plates-overview.webp)

## 切片设置

工程的全局预设为 **Bambu Lab P2S、0.4 mm 喷嘴、0.20 mm 层高、2 道墙、15% 填充、自动树状支撑**。第 1、5、8 盘按原方向打印。第 9 盘指定 90A TPU，切片前将对应料槽切换到手中耗材的配置。使用其他打印机时，先选机型、喷嘴和耗材，再切所选盘。

**分件设置**　第 2 盘灯镜座的层高为 0.08 mm。第 5 盘胯旋转件、第 8 盘膝支撑和胯侧摆件、第 11 盘合金嵌腿的填充率为 99%。第 9 盘脚底和滑轮单独设置了打印速度。切片前请保留这些设置。

## 嵌入式合金鸭腿

直接切片第 11 盘。装配时让 1 mm 铝合金嵌片的方孔对齐定位凸台，确认嵌片贴合承托面。第 6 盘的金属件建议只涉及躯干台和两片腿固定片。

[![膝支撑与铝片装配图解](previews/knee-inlay-assembly.jpg)](previews/knee-inlay-assembly.jpg) · [查看铝片定位孔示意图](previews/knee-inlay-insert.jpg)

## 来源与整理

基于 Pollen Robotics 的 Microduck 结构，汇集社区制作者的改进，由 kissqy 结合实机装配整理和适配。感谢官方与社区原作者。上游和社区原作各自保留原许可，kissqy 的原创修改适用项目分项许可。[许可与来源](../../LICENSE)

[鸭脸集成板安装图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install) · [采购清单](../../DUCK-SHOPPING-LIST.md) · [联系作者代打](../../docs/assets/purchase-wechat-qr.jpg) · [返回仓库首页](../../README.md)
