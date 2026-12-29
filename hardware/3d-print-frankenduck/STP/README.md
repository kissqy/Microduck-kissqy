**简体中文** | [English](README.en.md) | [Русский](README.ru.md)

# 鸭鸭 3D 零件 · STP 分面实体

**[下载全套 STP（45 件）](https://codeload.github.com/kissqy/Microduck-kissqy/zip/f62b2f1306b1d4ed7c90fd606528a099fb0cb23a)** · [原版 STL 和 3MF 打印包](../README.md) · [逐件数据](parts/STP-INDEX.csv) · [SHA-256](parts/SHA256SUMS)

对应 **2026 年 12 月 25 日版**打印包。整套下载约 106 MiB，解压后有 11 个独立 ZIP，按需再解压其中一组即可。下表按部位编号，打印盘号请看[摆盘指南](../README.md)。

| 下载 ZIP | 文件数 | 包内零件 | 大小 |
| --- | ---: | --- | ---: |
| [01 · 鸭脸与五官](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-01-Face.zip) | 5 | M4 带灯鸭脸、IMX219 无灯鸭脸、新眼睛、灯镜座、嘴巴 | 4.5 MiB |
| [02 · 头盖上壳](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-02-UpperShell.zip) | 1 | 通风格栅上壳，面数较多，建议单独打开 | 13.4 MiB |
| [03 · 下壳与颈部](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-03-HeadNeck.zip) | 6 | 头盖下壳、头部集成盖、侧倾件、旋转件、左右颈部固定件 | 6.3 MiB |
| [04 · 躯干与电池仓](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-04-Body.zip) | 4 | 原版左右壳、电池仓、躯干台 | 9.2 MiB |
| [05 · 自锁开关](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-05-Switches.zip) | 4 | 方形与圆形开关左壳、对应的两款按键帽 | 6.7 MiB |
| [06 · 胯部结构](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-06-Hips.zip) | 6 | 左右胯侧摆件、旋转件和固定片 | 9.3 MiB |
| [07 · 胯部外盖](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-07-HipCovers.zip) | 2 | 右胯外壳、左胯外盖 | 7.4 MiB |
| [08 · 腿部](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-08-Legs.zip) | 5 | 左右腿固定片、左右膝支撑、铝合金嵌入式鸭腿 | 7.7 MiB |
| [09 · 脚部](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-09-Feet.zip) | 6 | 左右脚、脚掌、脚底 | 12.4 MiB |
| [10 · 滑轮支架](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-10-RollerFrames.zip) | 2 | 左、右滑轮支架 | 14.7 MiB |
| [11 · 滑轮](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-11-Rollers.zip) | 4 | 四个滑轮，逐件对应原 STL | 15.3 MiB |

## 怎么改

每份 `.stp` 含一个以毫米为单位的分面实体，保留对应 STL 的位置和方向。导入后可用“缩放至适合”找到零件。各文件没有装配约束。

- **加孔或开槽**　选平面或新建基准面，画草图后拉伸切除。需要加筋时可拉伸并合并实体。
- **改圆孔**　原孔壁由许多小平面组成。扩孔时可按中心和新直径重新画圆切除。缩孔时先补实再开孔。
- **改圆角或复杂曲面**　STL 不含原始草图、约束和特征历史。需要连续曲面时，建议以现有截面为参考重新建模。打印继续使用原 3MF，以保留摆盘和切片设置。

## 转换与检查

2026 年 12 月 29 日从[打印包清单](../FILE-MANIFEST.json)中的 45 份 STL 转为 STEP AP214，合并共面三角片。头盖上壳、右胯外壳、左胯外盖和右脚掌的转换副本做了局部网格清理，源文件保持不变。

Open CASCADE 回读确认 **45 / 45** 均为单个有效闭合实体。外包尺寸按 0.001 mm 比较全部一致，最大相对体积差约 0.00042%。对局部清理前后的三角面做双向采样，观测到的最大距离约 0.034 mm，位于头盖上壳。此值仅描述采样结果，加工前仍需核对配合尺寸和公差。

[装配演示电池仓 STP（单独参考件）](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/Assembly-Reference-Battery-Holder.zip) 来自[教程显示模型](../../../docs/assets/assembly-battery-holder.stl)，与第 04 组的打印版几何不同。整套下载只含打印包对应的 45 件。

基于 Pollen Robotics 的 Microduck 和社区改件，由 kissqy 整理适配。转换件沿用各自来源的署名及许可。[查看分项许可](../../../LICENSE)
