**简体中文** | [English](README.en.md)

# kissqyduck 中控 V340

[下载 V340 中控（ZIP）](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v340/kissqyduck-Console-Studio-V340.zip) · [GitHub 发布页](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) · [新卡下载 R3 镜像](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz) · [中控源码](console/) · [配套固件源码](firmware/)

[从源码运行中控](console/README-SOURCE.md) · [固件源码与版本对应关系](firmware/README-SOURCE.md)

**本次发布中控，系统镜像沿用 R3。** 已有 R3 用户用电脑中控连接 ZERO，进入「系统维护」升级一次，之后手机就可以单独打开鸭鸭中控。

## 从 V322 到 V340

| 功能 | 可以怎么用 |
| --- | --- |
| 手机操控 | 浏览器里切换行走与头部模式、播放动作和表情、长叫或短叫、看视频、调音量和关机。系统页可查看舵机、电压和 IMU。 |
| 手机与电脑共享 AI | 两端使用 ZERO 上的同一套 AI 服务，可查看对话、拍照提问和配置模型、音色。已存于 ZERO 的 Key 可直接使用；原先只存于电脑的 Key 在任一端填一次即可。 |
| 蓝牙名称显示当前 IP | 鸭鸭联网后，手机或电脑都可以在系统蓝牙列表查看 `kissqy 当前IP`，无需配对。首次配网、换网络、户外连热点或忘记地址时都用得上。 |
| 操作与语音 | 电脑网页手柄可用左方向键触发装死。优化了 AI 回复在鸭鸭 HAT 扬声器上的播放，减少断续。 |

## 已有 R3 如何升级

完整解压 V340 ZIP。Windows 运行 `start.cmd`，macOS/Linux 运行 `bash start.command`。在电脑中控通过 SSH 连接 ZERO，进入 **系统维护** 执行升级。

| ZERO 当前版本 | 升级结果 |
| --- | --- |
| 原版 R3 · `control.127` | 升至随包 `control.128`，安装配套运动模型及手机中控等设备端应用，保留本机标定。 |
| 已用 V322 · `control.128` | 更新手机中控等设备端应用，保留现有固件、运动模型与标定。 |

新卡先刷 [R3 镜像](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v313/microduck-kissqy-zero3w-R3.img.xz)（[百度网盘](https://pan.baidu.com/s/1mGu_SiBGiYlzmvqPsVpfxw?pwd=km52)，提取码 `km52`）。首次配网时连接 `Microduck-kissqy` 热点（密码 `12345678`），打开 `http://10.42.0.1:8088` 设置 Wi-Fi。可在路由器「已连接设备」里找到 ZERO 的 IP，完成上面的首次升级。

## 在蓝牙列表查看鸭鸭的地址

ZERO 安装 V340 设备端组件并连上家庭 Wi-Fi 或手机热点后，在手机或电脑的 **设置 → 蓝牙** 中查看可用设备。比如看到 `kissqy 10.18.142.145`，鸭鸭当前的 IP 就是 `10.18.142.145`。无需配对，在同一网络的浏览器打开 `http://10.18.142.145:8091` 即可。每次使用时以蓝牙名称里的实际 IP 为准。

### 户外用手机连接鸭鸭

1. 把手机热点设为鸭鸭已保存的 Wi-Fi 名称和密码。打开移动数据和热点，再给鸭鸭开机。
2. 等鸭鸭连上热点，在手机系统蓝牙的「可用设备」里找到 `kissqy`，读出后面的 IP。
3. 用开热点的手机打开浏览器，输入 `http://实际IP:8091`。页面显示「ZERO 已连接」后，就能遥控鸭鸭和使用在线 AI。

![户外用手机连鸭鸭图解](https://github.com/user-attachments/assets/2f132f27-e8ad-47f5-903f-f9d21afb0f73)
