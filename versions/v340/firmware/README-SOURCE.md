# V340 随包原生固件源码

V340 的设备固件标识为 `1fa843-feetech-ft6-control.128`。本目录根部的 Cargo 工作区完整展开自该正式版随附的 `source/Microduck-Native-Build-Source-V317.tar.gz`。原生源码保留原归档名称、版本记录、测试夹具及编译资源；中控和 Zero 应用版本为 V340。

| 内容 | 来源 |
| --- | --- |
| 原生 Rust、C 工作区（295 个文件） | V340 随包的原生源码归档，SHA-256 为 `f61edac971da8f4b83bb4bb7d90913356ca74902b65134c68e7b46daca90470a`。构建记录见 [SOURCE-V317.json](SOURCE-V317.json)。 |
| 安装与设备管理脚本、服务配置 | [release-installer/](release-installer/) 中的文本来自同一正式版的 `updates/Microduck-Robotd-FT6-R17.tar.gz`，包括 GameSir 手柄桥接 C 源码与系统修复脚本。 |
| 五个维护模块 | 维护归档 `updates/Microduck-Maintenance-V318.tar.gz` 中的 `maintenance_worker.py`、`board_audio.py`、`ai_hat_audio.py`、`ai_audio_meter.py` 和 `power_control.py` 与 [console/](../console/) 中的同名文件逐一相同。 |

原生工作区依附带 [LICENSE](LICENSE) 和各组件声明使用。部署脚本及第三方组件按 [release-installer/](release-installer/) 内随附许可分别使用；配套运动策略沿用项目逐模型许可说明。运行所需的预编译程序、策略权重、声效和 ONNX Runtime 动态库由 [V340 正式安装包](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) 提供。
