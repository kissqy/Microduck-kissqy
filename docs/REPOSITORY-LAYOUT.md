**简体中文** | [English](REPOSITORY-LAYOUT.en.md) | [Русский](REPOSITORY-LAYOUT.ru.md)

# 仓库目录与版本

## 当前网站结构 · 2026-12-06

网站只保留五个内容页面，详细内容在所属页面内展开。404 兼容跳转与 Google 验证文件属于技术文件。

| 页面 | 内容归属 |
| --- | --- |
| [首页](https://kissqy.github.io/Microduck-kissqy/) | 项目介绍、四部曲、打印件、实机视频照片与交流群 |
| [01 采购清单](https://kissqy.github.io/Microduck-kissqy/build/shopping.html) | 全部成品板、整机零件、完整手工焊 PCB／元件／工具明细 |
| [02 装配接线](https://kissqy.github.io/Microduck-kissqy/build/assembly.html) | 3D 爆炸模型、编号、中位、分部装配与测试接线 |
| [03 让鸭子走起来](https://kissqy.github.io/Microduck-kissqy/build/start.html) | 最新中控、R4 刷卡、连接、标定、手柄、手机与 AI |
| [04 训练新动作](https://kissqy.github.io/Microduck-kissqy/build/advanced.html) | 训练流程、源码说明与页内训练预览 |

[下载 V490 中控 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip)（[百度网盘 · 提取码 emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb)），配套 ZERO 应用 V198、运动内核 V157。新卡使用 R4 镜像，已有 R3 可保留原卡升级。已有版本目录保留为工程归档。

项目状态：网站内容合并完成。Known-Good 固件、模型、几何与实机验收继续以[既有基线](../microduck-hd1910/docs/BASELINE.md)为准，本次网站修改不增加实机验收结论。上线后的五页使用流程已复核。后续文档维护只沿用这套五页结构与统一下载入口。

## 为什么还会看到较大的文件

| 内容 | 位置与用途 |
| --- | --- |
| 成品下载 | [下载 R4 镜像（.img.xz）](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [百度网盘 · 提取码 6zyp](https://pan.baidu.com/s/11XkGaAf47ePkGCNjC_KLCQ?pwd=6zyp) · [下载 V490 中控 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [V490 发布说明](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490) |
| 训练配置与参考数据 | `microduck-hd1910/training-console/data/`，供独立训练中控查看参数；V167 冻结源码也保留原训练资料。 |
| 在线演示资源 | `docs/`，GitHub Pages 从此目录发布；3D 资源和训练参数副本为演示独立运行所需。 |
| 构建基线 | `versions/v167/release-assets/build-baselines/`，一份固定 V164 ZIP，用于复现 V167 安装包。旧根目录已移除，现有链接与旧源码包装工具使用此归档位置。 |
| 历史参考证据 | `versions/v167/microduck-hd1910/firmware/verification/official-reference/`，固定上游来源、模型和原始抓取记录。 |

根目录不再保留重复的 `release-assets/`。归档中的 ZIP、固件校验文件与固定构建基线沿用已有文件对象；本次仅调整下载和资源定位路径。冻结的版本源码与发布包没有改动。

## 2026-11-12 源码清理

公开 V167/control.43 源码移除了 41 个旧版一次性工具和 1 个未编译的试验模块；59 份完全相同的模型资料改由 `prepare-V167.py` 从 `policies/` 按哈希恢复。受控源码树共移除 101 个文件、约 3.99 MiB；这不缩减已发布运行包，也不清除 Git 历史。

完整清单、验证和原有测试失配见[源码清理审计](../versions/v167/microduck-hd1910/docs/SOURCE-CLEANUP-20261112.md)。已发布中控与固件包继续保持原版本和字节。

## 此前整理

- 合并两套完全相同的官方参考快照，保留原始文件与来源记录；旧路径的 SHA256 对照保留在 `REFERENCE-LAYOUT.json`。
- 删除左脚踢球模型的重复别名目录，文档索引指向实际使用的目录。
- 删除未参与当前发布的 V160/V162/V163 构建脚本、V147 打包脚本和过时的独立站起测试；当前构建只保留 V167 入口。
- 历史站立模型的两个重复二进制改由 `prepare-V167.py` 从 `policies/stand/` 校验恢复，旧测试入口保持可用。
- 在线演示版本标识同步为 V167 / control.43；演示读数仍是模拟值。
- 补齐原始参考文档的相对链接入口，保持原文快照字节不变。

完整固件、中控 ZIP、运动模型和训练参数内容保持原发布版本。本次整理不清除 Git 历史，已经提交的旧大文件仍可能出现在历史对象中。
