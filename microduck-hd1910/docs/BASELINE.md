**简体中文** | [English](BASELINE.en.md)

# 发布基线与验证范围

## 当前发布 · 2026-12-02

**V340 中控 · 随包固件 `control.128` · R3 系统镜像。** 在 R3 原卡上升级即可安装手机中控。手机和电脑共用 Zero 的 AI 服务，鸭鸭连上 Wi-Fi 后可从蓝牙名称查看当前 IP。[V340 更新与升级指南](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340)

## R3 镜像验收 · 2026-11-24

**R3 系统镜像 · V315 电脑中控 · 机器人固件 `control.127`** · Microduck 0.15.1 · R10 · 11 ONNX

三张新 TF 卡分别写入 R3，三张均在第一次上电时启动并开启配网热点。 [验收记录与安装图解](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v313)

**当时计划的 Reference Duck 下一项实机验证**为在 control.127 上复核 HAT 编号、中位校准和模式切换，记录实测结果。

以下 V167 资料为历史记录，不代表当前最新发布版本。


本历史线公开版本为 **R17 V167 / control.43 + Training R1.5.27**，官方基线为 **0.15.1**。身份与哈希见 [PUBLICATION-MANIFEST.json](../PUBLICATION-MANIFEST.json)。

**V167 更新：修复鸭身抖动的问题。**

| 组件 | 当前版本 |
| --- | --- |
| 官方固件 | daemon-v0.15.1，`1fa84386f07884e27866411bc1ba166977bced95` |
| HD1910 固件 | `1fa8438-feetech-ft6-control.43`，API40 |
| 机器人中控 | R17 V167，`1.0.167` |
| 训练中控 | R1.5.27；14 类动作、35 种配方 |
| 训练引擎 | microduck_rl `8d0db74916a4f833d1d9b95d6a1d7f4d13b9d5ec` |
| 系统镜像 | Public Image R1，首次配网 R5；镜像仍预装 control.40 |

## 文件位置

- `firmware/`：固件源码、安装脚本、模型、测试和许可证。
- `firmware/console/`：V167 中控源码及随包固件载荷。
- `training-console/`：R1.5.27 训练中控，保持原发布内容。
- `versions/v167/release-assets/`：V167 中控和 R1.5.27 训练中控完整 ZIP。
- `versions/v167/release-assets/build-baselines/`：一份 V164 ZIP，仅用于复现构建基线。
- 系统镜像：已有 `public-image-r1` Release；刷卡后通过 V167 中控安装随包固件，升级到 control.43。

源码目录不再内嵌旧版完整 ZIP，也不保存已编译程序、ONNX 动态库及打包模型的第二份二进制。构建所需资源由 `firmware/prepare-V167.py` 校验并恢复，生成文件已加入 Git 忽略规则。说明见 [V167 构建指南](../firmware/BUILDING-V167.md)。

## 验证范围

公开镜像此前已通过重刷卡、首次配网、SSH、机器人通信和 R17 识别。作者提供的当前实机运行标识为 `1fa8438-feetech-ft6-control.43`。

`firmware/verification/v167/` 保存此前编译阶段的 237 项 Rust 测试、18 项 Python 测试及十个 ARM64/QEMU 模型加载与首次推理记录。本次整理只核对交付包、源码、资源恢复和校验清单，没有重新编译或操作机器人。

## V167 历史 Known-Good 与当时的下一步

V167 阶段的软件发布参考为 **0.15.1 + R17 V167 / control.43 + Training R1.5.27**；系统镜像仍使用已重刷验证的 **Public Image R1**，不同动作的验收范围按各自实测记录执行。

2026-11-12 已完成公开中控与固件的源码清理修订 1：移除旧工具与未引用模块，按哈希恢复重复模型资料。已通过资源恢复、198 项指定 Python 检查和中控启动检查；没有 Rust/ARM64 重编译或实机验收，不建立新的运行 Known-Good。详见[源码清理审计](SOURCE-CLEANUP-20261112.md)。

**该历史阶段的下一步：在既有 Linux/WSL 环境完成清理后源码的 Rust 与 ARM64 构建验收。** 一次只验证一个变量。
