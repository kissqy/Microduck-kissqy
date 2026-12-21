**简体中文** | [English](ASSEMBLY-NOTES.en.md) | [Русский](ASSEMBLY-NOTES.ru.md)

# 🔧 装机与使用注意事项

以下为 kissqy 在本项目实机装配和运行中总结的注意事项，记录于 2026-10-22。

## ZERO 使用 5 GHz Wi-Fi

**使用无线手柄时，将 Radxa ZERO 3W 连接到路由器的 5 GHz Wi-Fi。** 这里的“5G Wi-Fi”指 5 GHz 无线局域网频段。

作者实机遇到过：ZERO 使用 2.4 GHz Wi-Fi 时，与手柄的 2.4 GHz 无线通信相互干扰，出现 ZERO 断网、SSH 超时或无法连接。因此，本项目装机和使用时按 **ZERO 连接 5 GHz Wi-Fi** 配置，避免与手柄共用 2.4 GHz 频段。

- 路由器开启 5 GHz 网络；若双频合一不方便确认，分开两个频段的 Wi-Fi 名称，让 ZERO 明确连接 5 GHz。
- 手柄接入后出现断网或 SSH 连不上，先确认 ZERO 实际连接的频段。连接名里有“5G”不等于实际一定连在 5 GHz。
- 可在 ZERO 的终端执行下面的只读命令，查看当前连接（`IN-USE` 列标记为 `*`）的频率：

```bash
nmcli -f IN-USE,SSID,FREQ,SIGNAL device wifi list
```

## ToF 与喇叭接线

元件面朝上、40 针双排孔在上，J5 从上往下依次为 ④ SCL、③ SDA、② 3.3 V（接 ToF 的 VIN）、① GND。喇叭接 J1，① SPK_R_P（＋），② SPK_R_N（−），② 勿接 GND。[HAT 接线与线序图](../hardware/AMP2.0-VERSION.md#tof-与喇叭接线图解) · [在线装配页](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#hat-wiring)

## 电池取电与 HUB 接入

当前只提供 **HUB V3 全 AMP2.0 接口工程**。电池经香蕉取电板和匹配的 AMP2.0 成品线接入 CN1：**1 脚留空、2 脚 VIN（＋）、3 脚 GND（−）**。总线与电源分别使用对应配套线束，按实板丝印核对。[下载 HUB V3 原理图与 PCB](../hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2)。

## HUB 已带总电源缓冲电容

**本仓库 HUB（¥69）已集成 1000 µF 总电源缓冲电容，可缓冲舵机瞬时负载，防止供电瞬时压降导致 ZERO 重启；无需另外购买或重复安装电容。** 电池电源接入 HUB 的 VIN／GND。

- 按实板丝印确认输入正负极，并检查电容极性。
- 缓冲电容用于应对舵机瞬时负载；电池、线材与取电触点仍需接触可靠。

[使用说明目录](README.md) · [HAT / IMU / HUB 板卡说明](../hardware/README.md)

## 新版香蕉取电板 · ¥39

新版香蕉取电板 **¥39／块**，AMP2.0 卧式接口，配套成品线直插 HUB V3，免焊装配。

[接线 / Wiring](../hardware/BANANA-POWER.md)

| 电池触点端 / Battery contacts | 背面线束 / Rear wiring |
| --- | --- |
| ![Battery](assets/boards/banana-battery-front-white.jpg) | ![Wiring](assets/boards/banana-battery-rear-white.jpg) |
