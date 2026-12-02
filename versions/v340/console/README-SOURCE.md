# kissqyduck V340 中控源码

电脑中控入口是 `console.py`，手机网页在 `static/mobile/`。Zero 端的网页入口是 [zero_web.py](zero_web.py)，手机和电脑共用的 AI 服务见 [zero_ai_host.py](zero_ai_host.py)。配套原生固件 `control.128` 的源码放在[同级 firmware 目录](../firmware/)。

## 从源码运行

1. 下载并保留原文件 [kissqyduck-Console-Studio-V340.zip](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v340/kissqyduck-Console-Studio-V340.zip)。
2. 在本目录运行以下命令，把最后一个参数换成运行包的实际路径。Windows 可用 `py` 代替 `python3`。

   ```sh
   python3 prepare-resources.py /path/to/kissqyduck-Console-Studio-V340.zip
   ```

3. Windows 运行 `start.cmd`，macOS 或 Linux 运行 `bash start.command`。

脚本从已下载的 ZIP 恢复 3D 数据、教程图片、升级包、蓝牙依赖和 Windows SSH 密码助手，并核对 SHA-256。Windows 助手的 C 源码在 [src-tools/ssh-askpass-windows.c](src-tools/ssh-askpass-windows.c)。

## 版本对应

正式运行包 SHA-256 为 `9106f5e124b4eaad3a45eb10922471642981a61f48c7c1c2b55b38861cd0bc86`。[源码校验清单](SOURCE-SHA256SUMS.txt)记录逐文件从 V340 运行包提取的内容，[运行资源清单](RESOURCE-MANIFEST.json)记录恢复项的大小与校验值。[来源记录](SOURCE-IDENTITY.json)列出版本、文件数量及 Windows 助手的来源。
