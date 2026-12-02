**简体中文** | [English](REPOSITORY-LAYOUT.en.md)

# 仓库目录与版本

## 从版本目录进入

从 [versions/](../versions/) 选择当前正式版或历史版本。

| 目录 | 版本与内容 |
| --- | --- |
| [versions/v340/](../versions/v340/README.md) | 当前 V340 中控、随包 control.128、R3 升级和手机访问指南。 |
| [versions/v315/](../versions/v315/) | R3 镜像与 V315／control.127 历史资料。 |
| [versions/v260/](../versions/v260/) | 历史版本：Studio V260 / control.102 / 系统镜像 R2 / 配网 R10；中控源码在 `console/`，固件源码在 `firmware/`。 |
| [versions/v167/](../versions/v167/) | 历史发布：R17 V167 / control.43；保留 `microduck-hd1910/` 源码和 `release-assets/` 构建资源的原相对结构。R1 镜像原预装 control.40。 |
| `microduck-hd1910/` | 保留的源码兼容位置。根 `release-assets/` 已退休，运行包和构建基线统一使用 `versions/v167/release-assets/`。 |
| `microduck-hd1910/training-console/` | 独立训练中控 R1.5.27，版本号不与机器人中控混用。 |
| `hardware/` | 共享的板卡、3D 打印件和硬件资料。 |
| `docs/` | 共享教程与 GitHub Pages 在线演示；演示使用模拟数据。 |

V167 的中控源码位于 [microduck-hd1910/firmware/console/](../versions/v167/microduck-hd1910/firmware/console/)，固件位于 [microduck-hd1910/firmware/](../versions/v167/microduck-hd1910/firmware/)。构建说明见 [BUILD.md](../versions/v167/microduck-hd1910/docs/BUILD.md)。保留内部目录深度，是为了让打包脚本和固定基线继续按原相对路径定位。

各版本的实测范围见[发布基线](../microduck-hd1910/docs/BASELINE.md)。

## 为什么还会看到较大的文件

| 内容 | 位置与用途 |
| --- | --- |
| 成品下载 | [下载 R3 镜像（.img.xz）](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz) · [下载 V340 中控（.zip）](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v340/kissqyduck-Console-Studio-V340.zip) · [V340 更新说明](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) |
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
