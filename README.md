



<p align="center"><img src="docs/newyear-2027-zh.svg" width="100%" alt="祝所有鸭友　2027年 · 羊羊得意　要咩有咩" /></p>






<!-- duck-king-video:start -->
<p align="center">
  <a href="https://www.bilibili.com/video/BV1kuyjzjEC1/"><img src="docs/assets/video-getting-started.svg" width="49%" alt="首次使用仓库？从这里开始 · 观看视频 (Bilibili)" /></a>
  <a href="https://www.bilibili.com/video/BV1TY2wzHEgy/"><img src="docs/assets/video-assembly-calibration.svg" width="49%" alt="安装与标定详细解说 · 观看视频 (Bilibili)" /></a>
</p>
<!-- duck-king-video:end -->

**简体中文** | [English](README.en.md) | [Русский](README.ru.md) · [Gitee 国内仓库](https://gitee.com/kissqy/microduck-kissqy)

<div align="center">

# 🦆 Microduck 飞特 HD1910 复刻

**从零做一只会走的机器人鸭，先体验现成动作，再探索中文 AI 与训练。**

Radxa ZERO 3W · 15 × 飞特 HD1910 · 配套 HAT / IMU / HUB

**[▶️ 自由探索模式实机视频 · B 站](https://www.bilibili.com/video/BV1h1k9z8E1G/)** · **[M4 补光鸭脸专题](https://kissqy.github.io/Microduck-kissqy/build/face.html)**

</div>

**Microduck-kissqy** 是 kissqy 基于 [Pollen Robotics Microduck](https://github.com/pollen-robotics/microduck) **0.15.1** 完成的飞特 HD1910 双足机器人鸭个人复刻项目。

- **制作与运行：** 系统镜像、中文机器人中控、配套现成 ONNX 动作模型、自制 HAT／独立躯干 IMU／HUB 和飞特 HD1910 适配的全套 3D 打印资料（STL／3MF）。
- **交互与进阶：** 中文 AI 语音、摄像头视觉与动作调用，以及独立强化学习训练中控。

[实机展示](#实机视频与照片) · [为什么选我们](#为什么选择-microduck-kissqy) · [从零复刻](#从零复刻) · [下载与版本](#下载与版本) · [硬件与打印](#硬件与打印资料) · [中控与AI](#中文中控与-ai) · [训练](#训练自己的动作) · [使用范围](#使用范围与授权)


---

## 从零复刻

**正常复刻无需自行训练模型。** 配套现成动作模型，装好、刷机并完成本机标定后即可体验。

<table width="100%">
  <tr>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/shopping.html"><b>① 我要花多少钱、买什么？</b></a><br><br>直接查看采购明细与参考总价，按清单备齐舵机、主控、板卡与零件。<br><sub>预算与采购</sub></td>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/assembly.html"><b>② 我要怎么装？</b></a><br><br>完成部位装配、3D 结构与端子接线，核对舵机安装方向。<br><sub>装配与接线</sub></td>
  </tr>
  <tr>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/start.html"><b>③ 我要让鸭子走起来</b></a><br><br>刷机、配网、标定，使用配套现成模型行走。<br><sub>刷机与首次行走</sub></td>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/advanced.html"><b>④ 进阶玩法（可选）</b></a><br><br>想自训新动作或学习强化学习训练流程时，再进入。<br><sub>正常复刻无需先做训练</sub></td>
  </tr>
</table>

已经完成的步骤可以直接跳过。**前三步完成正常复刻，第 4 步为可选进阶。**

[网站首页](https://kissqy.github.io/Microduck-kissqy/) · [采购清单](https://kissqy.github.io/Microduck-kissqy/build/shopping.html) · [3D 爆炸模型](https://kissqy.github.io/Microduck-kissqy/build/model.html) · [测试接线](https://kissqy.github.io/Microduck-kissqy/build/wiring.html) · [安装图文教程](https://kissqy.github.io/Microduck-kissqy/build/assembly.html) · [让鸭子走起来](https://kissqy.github.io/Microduck-kissqy/build/start.html) · [训练新动作](https://kissqy.github.io/Microduck-kissqy/build/advanced.html)


---

### 手机中控：户外也能玩，出门也能用 AI

手机和鸭鸭连接同一 Wi-Fi 或手机热点，浏览器打开即用，无需 App，电脑可以关掉；户外用热点时开启移动数据。

- **手机操控：** 行走、头部、表情、实时视频与系统状态。
- **户外 AI：** 语音聊天、拍照识别，与电脑共用配置、Key 和记录。
- **蓝牙查 IP：** 找到 `kissqy 当前IP`，无需配对，浏览器输入地址即可。

已有 R3：在中控 **系统维护** 中升级原卡；首次刷卡用 [R4 镜像](#下载与版本)。

[下载 V490 中控 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [百度网盘 · 提取码 emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) · [手机使用教程](https://kissqy.github.io/Microduck-kissqy/build/start.html#mobile) · [AI 开通教程](https://kissqy.github.io/Microduck-kissqy/build/start.html#ai-activation) · [V340 源码](versions/v340/console/)

<table>
<tr>
<td width="50%" align="center" valign="middle">
<a href="https://kissqy.github.io/Microduck-kissqy/build/start.html#mobile"><img src="docs/assets/tutorials/mobile-console-v484-newyear.webp" width="280" alt="kissqyduck 手机中控实拍：摄像头、行走摇杆、转向、HOME、卸力以及操控、AI、系统入口" /></a><br>
<sub>手机中控实拍</sub>
</td>
<td width="50%" align="center" valign="middle">
<b>💬 微信扫码，加群交流</b><br><br>
<a href="docs/assets/community-wechat-qr-source-group5-20270102.webp"><img src="docs/assets/community-wechat-qr-source-group5-20270102.webp" width="280" alt="Microduck 开源五群二维码" /></a><br>
<sub>装配、标定与开发交流<br>五群二维码在 2027 年 1 月 9 日前有效<br>点击二维码查看原图</sub>
</td>
</tr>
</table>

### 🖨️ 鸭子全套打印件 · 全新优化缝合怪版

**12 月 25 日更新**　调整了摆盘和分件切片参数。第 11 盘合金鸭腿优化了螺丝沉孔，降低孔边开裂风险。第 4 盘滑轮鞋支架更易拆装，保留脚踝舵机和上座就能换鞋。

飞特 HD1910 打印包包含 45 个 STL 和一个 11 盘 Bambu Studio 工程。带灯 M4 鸭脸选第 2 盘，**无 LED 的 IMX219 鸭脸选第 3 盘**，ToF 开窗外扩 45°，保留 M2 螺丝孔和新鸭眼安装位。方形开关左壳选第 7 盘，圆形选第 10 盘。

<p><a href="docs/assets/frankenduck-print/project-02.png"><img src="docs/assets/frankenduck-print/layout-02.webp" width="30%" alt="第 2 盘 · 带灯鸭脸与灯镜座"></a> <a href="docs/assets/frankenduck-print/project-08.png"><img src="docs/assets/frankenduck-print/layout-08.webp" width="30%" alt="第 8 盘 · 头盖上壳、躯壳与电池仓"></a> <a href="docs/assets/frankenduck-print/project-09.png"><img src="docs/assets/frankenduck-print/layout-09.webp" width="30%" alt="第 9 盘 · 90A TPU 脚底与滑轮"></a></p>

从左到右为第 2 盘带灯鸭脸与灯镜座、第 8 盘头盖与躯壳、第 9 盘 90A TPU 脚底与滑轮。

[下载全新缝合怪打印包](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/%E5%85%A8%E6%96%B0%E4%BC%98%E5%8C%96%E7%BC%9D%E5%90%88%E6%80%AA%E9%B8%AD%E9%B8%AD3D%E6%89%93%E5%8D%B012%E6%9C%8825%E6%97%A5.rar) · [MakerWorld 打印配置](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-quan-xin-you-hua-feng-he#profileId-4072396) · [查看优化说明与 11 盘摆盘图](hardware/3d-print-frankenduck/README.md)

**[下载全套 STP（45 件）](https://codeload.github.com/kissqy/Microduck-kissqy/zip/f62b2f1306b1d4ed7c90fd606528a099fb0cb23a)** · [按部位下载与编辑说明](hardware/3d-print-frankenduck/STP/README.md)

## 实机视频与照片

### 🎬 实机视频

<!-- Nonbreaking spacer keeps GitHub video columns at a consistent minimum width. -->
<table>
<tr>
                  <td width="360" valign="top"><video aria-label="自主捡物实机视频" src="https://github.com/user-attachments/assets/c87cb49f-ff0a-46e9-923f-130ae2a76a62" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
      <td width="360" valign="top"><video aria-label="唱歌灯光联动演示视频" src="https://github.com/user-attachments/assets/57a6f1cd-e506-4ce4-975e-0da16fe4e20b" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
    <td width="360" valign="top"><video aria-label="滑轮实机视频" src="https://github.com/user-attachments/assets/c4f18f99-c091-46f1-8f82-9b9cd939b650" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
                    <td width="360" valign="top"><video aria-label="夜晚实机视频" src="https://github.com/user-attachments/assets/22519c77-dc5f-4ab3-bbae-3b1729e20ca8" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="自由探索模式实机视频" src="https://github.com/user-attachments/assets/faea869c-b8e3-4fc9-ad3b-96ac602b4937" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
      <td width="360" valign="top"><video aria-label="LED脸板实机演示" src="https://github.com/user-attachments/assets/28848904-d696-4fec-bedf-225c60e9df86" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
          <td width="360" valign="top"><video aria-label="LED自锁开关实机视频" src="https://github.com/user-attachments/assets/c7b7b08a-c9b6-4a0a-bc03-21e8a450b3a7" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
            <td width="360" valign="top"><video aria-label="激光追踪实机视频" src="https://github.com/user-attachments/assets/7d3de91b-db72-484d-b417-99568fbe9a33" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
    <td width="360" valign="top"><video aria-label="奔跑吧鸭鸭" src="https://github.com/user-attachments/assets/8abb521b-f9b8-4ba3-8710-97dcf2b73a70" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="实机演示" src="https://github.com/user-attachments/assets/02fb6868-f065-410f-9eaa-304ac3960e17" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="实机演示1" src="https://github.com/user-attachments/assets/3cee1526-86f9-4763-92ae-706c8816d8e4" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="实机演示2" src="https://github.com/user-attachments/assets/bc18f817-871f-45aa-9c91-64fe6f04ee5f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="实机演示3" src="https://github.com/user-attachments/assets/2d98e2c5-3135-4316-ab43-ffc6b0b2101f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="实机演示4" src="https://github.com/user-attachments/assets/fc265461-3bab-4ecd-8a82-e4981d8194c4" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/5cc34fe4-1858-485c-ae48-40f5e1c6180d" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/3f519ac0-e443-4638-9ad6-9476ee76a386" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/008bb58b-7bbd-4de7-9687-9b6ef2d42ed7" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/0a3edb38-0c25-429a-b552-94ea04881bf3" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/0ec5b46b-1ec0-483a-a95d-3b3f307e155f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/d09a6bfe-7a28-4266-ba90-de2b331472ad" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/a604c0e0-af01-413f-ab00-99ccd26db8d5" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/4508d91c-e91c-40f4-8c3e-5ca5a3f959c3" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/fd0dfafd-dd02-4852-940c-33706c287e9d" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video src="https://github.com/user-attachments/assets/693a3272-d814-42f6-86b3-be5cb3b35b0f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
</tr>
</table>

[🎬 查看全部实机视频 · 抖音 →](https://www.douyin.com/user/MS4wLjABAAAAreAIt9HOU709zTxGNJO0eClwbaTKpDbItTruNTEnfiGiXNJjB2y7YdNndIN6mlk-)

<p><b>📷 小鸭实拍图集</b> · <a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-gallery">11 张照片 · 查看图集 →</a></p>

<table>
<tr>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-10"><img width="70" alt="Microduck 穿着橙色滑轮鞋，双腿展开站在游戏垫上" src="docs/assets/showcase/roller-standing-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-11"><img width="70" alt="Microduck 在游戏垫上收腿坐下，两只白色前轮朝向镜头" src="docs/assets/showcase/roller-seated-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-08"><img width="70" alt="蓝色补光下，白色 Microduck 坐在桌面上，头侧的指示灯亮起" src="docs/assets/showcase/night-seated-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-09"><img width="70" alt="白色 Microduck 站在桌面上，头部的蓝色补光向前照亮桌面" src="docs/assets/showcase/night-standing-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-04"><img width="70" alt="侧前方站立的白橙色 Microduck，背景是橙黄色大鸭子" src="docs/assets/showcase/outdoor-04-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-07"><img width="70" alt="白橙色 Microduck 在蓝天下的乐园广场正面站立" src="docs/assets/showcase/outdoor-07-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-03"><img width="70" alt="阳光下的白橙色 Microduck，完整展示头部、身体与双腿" src="docs/assets/showcase/outdoor-03-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-05"><img width="70" alt="白橙色 Microduck 的侧面，展示躯干和腿部结构" src="docs/assets/showcase/outdoor-05-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-02"><img width="70" alt="绿植和彩色建筑前站立的白橙色 Microduck" src="docs/assets/showcase/outdoor-02-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-06"><img width="70" alt="白橙色 Microduck 坐在木质长椅上，双脚朝向镜头" src="docs/assets/showcase/outdoor-06-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery#photo-01"><img width="70" alt="绿植和彩色建筑前坐着的白橙色 Microduck 正面合影" src="docs/assets/showcase/outdoor-01-thumb.webp" /></a></td>
</tr>
</table>

<sub>以上为实机视频；下方中控在线演示使用模拟数据，不连接实机或真正训练。</sub>


---

<!-- replica-choice:start -->
## 为什么选择 Microduck-kissqy？

**从 0 到进阶，一套完整的鸭鸭复刻方案。**

软件、硬件、现成运动模型、**飞特 HD1910 适配打印件**、各类教程和独立训练中控集中提供，串起从采购、打印装配、刷机配网和本机标定，到日常使用、中文 AI 与自训新动作的完整流程。

<table width="100%">
  <tr>
    <td width="400" valign="top"><b>🦆 现成动作，正常复刻无需训练</b><br><br>提供行走、坐下站起、低头捡取、前滚翻、左右踢球，以及滑轮对称滑行、蹲下、原地转和倒地起身等动作资源。<br><br><sub>完成装配、刷机和本机标定后，使用对应发布包的配套模型。</sub></td>
    <td width="400" valign="top"><b>🎮 中文中控，继续体验 AI 互动</b><br><br>从连接、舵机与 IMU 标定，到查看 3D 姿态、关节反馈、摄像头、手柄与固件维护，均有中文操作入口。V340 可从手机或电脑使用鸭鸭上的同一套 AI，支持中文对话、拍照识别、音色角色与动作调用。<br><br><sub>AI 需自行配置对应服务凭据，并保持联网。</sub></td>
  </tr>
  <tr>
    <td width="400" valign="top"><b>🔧 配套软硬件，按同一套参考方案制作</b><br><br>自制 HAT／IMU／HUB 的电路工程、材料清单、打印件、接线、镜像和固件集中提供，既可自行制作板卡，也可选择成品板。<br><br><sub>参考配置为 ZERO 3W 与 15 个 HD1910；第三方板卡和机械改动需另行核对。</sub></td>
    <td width="400" valign="top"><b>🧠 作者自训成果，进阶有训练工具</b><br><br>提供模型来源说明与实机展示。独立训练中控支持任务与配方选择、训练队列、奖励曲线、仿真评估和 ONNX 导出。<br><br><sub>先使用现成成果完成自己的鸭子，再按需要研究新动作。</sub></td>
  </tr>
</table>

**本项目是社区 HD1910 动作资源的主要来源。**

fanhao 的镜像模型说明将其中 **10 个模型的作者标为 kissqy**，并记录保留原始权重。[查看对方的来源说明](https://github.com/fanhao375/microduck-replica/blob/master/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt)。

**[先看我们的优势，再看其他仓库缺少什么 →](https://kissqy.github.io/Microduck-kissqy/#why-us)**

<sub>对比资料核查截至 <b>2026-11-18</b>；只对应当日公开版本。<br>[文字版与逐项依据](docs/MICRODUCK-COMPARISON.md) · 含官方 Microduck、陆吾 XGO-Duck、AI-FanGe、fanhao375、OpenMicroDuck 与本项目。</sub>
<!-- replica-choice:end -->


---

## 下载与版本


**电脑中控使用 V490，系统镜像为 R4。已有 R3 可用原卡升级。**

| 要做什么 | 直接入口 |
| --- | --- |
| 下载机器人中控 | [下载 V490 中控 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [百度网盘 · 提取码 emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) |
| 给新 TF 卡刷系统 | [下载 R4 系统镜像](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [百度网盘 · 提取码 k9wc](https://pan.baidu.com/s/1QfAkOznJJiBTF9Yud40Fdw?pwd=k9wc) · [刷卡图文教程](https://kissqy.github.io/Microduck-kissqy/build/start.html#flash) |
| 已有 R3，升级原卡 | [中控升级与固件维护](https://kissqy.github.io/Microduck-kissqy/build/start.html#firmware) |
| 训练新动作 | [第四部：训练流程、预览与源码](https://kissqy.github.io/Microduck-kissqy/build/advanced.html) |

> [!NOTE]
> **关于 kissqy 自训练模型**
>
> 欢迎大家用我们训练的动作模型复刻自己的鸭鸭。分享模型时，请保留 kissqy 署名、原仓库链接及许可说明。请勿将现成模型改名或重新打包后宣称为自己训练的成果。
>
> **自训练模型已完成权重指纹留档，可进行来源核验。** [查看模型使用与授权说明](microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.md)

**[V490 发布说明](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490) · 2027-01-01 · ZERO 应用 V198 · 运动内核 V157**

已有 R3 可用原卡升级，新卡先刷 R4。请把 V490 完整解压到新目录，从新目录启动。完整包超过 V360 的导入上限。

[技术专题](https://kissqy.github.io/Microduck-kissqy/topics/) · [实机视频与照片](https://kissqy.github.io/Microduck-kissqy/gallery/)

## 硬件与打印资料

### 🔧 配套板卡

HAT、IMU 和 HUB 由作者设计，经实机验证，由**嘉立创 SMT 贴片生产**。下方可查 HAT、IMU 与 HUB 的电路工程、材料清单和制作记录。

<table width="100%">
  <tr>
    <td width="25%" align="center" valign="top"><strong>HAT</strong><br /><a href="docs/assets/boards/hat-white.webp"><img src="docs/assets/boards/hat-white.webp" width="200" alt="HAT 主板正反面" /></a></td>
    <td width="25%" align="center" valign="top"><strong>HUB</strong><br /><a href="docs/assets/boards/hub-white.webp"><img src="docs/assets/boards/hub-white.webp" width="200" alt="HUB V3 分线供电板三视图" /></a></td>
    <td width="25%" align="center" valign="top"><strong>IMU</strong><br /><a href="docs/assets/boards/imu-white.webp"><img src="docs/assets/boards/imu-white.webp" width="200" alt="独立躯干 IMU 板" /></a></td>
    <td width="25%" align="center" valign="top"><strong>香蕉取电板</strong><br /><a href="hardware/BANANA-POWER.md"><img src="docs/assets/boards/banana-white.png" width="200" alt="香蕉取电板的双插针和卧式接口" /></a></td>
  </tr>
  <tr>
    <td width="25%" align="center" valign="top"><strong>鸭脖集成板</strong><br /><a href="docs/assets/boards/neck-integrated-white-20261207.jpg"><img src="docs/assets/boards/neck-integrated-white-20261207.jpg" width="200" alt="鸭脖集成板与颈部舵机上的安装位置" /></a></td>
    <td width="25%" align="center" valign="top"><strong>自锁开关香蕉板</strong><br /><a href="docs/assets/boards/banana-switch-white.webp"><img src="docs/assets/boards/banana-switch-white.webp" width="200" alt="自锁开关香蕉板的按键、插座和双香蕉插针" /></a></td>
    <td width="25%" align="center" valign="top"><strong>LED 鸭脸板 M4</strong><br /><a href="docs/assets/boards/face-m4-both-white.webp"><img src="docs/assets/boards/face-m4-both-white.webp" width="200" alt="M4 鸭脸板正面和背面，上图为补光灯和测距窗口，下图为 IMU 和四芯接口" /></a></td>
    <td width="25%" align="center" valign="top"><strong>独立 ToF R2</strong><br /><a href="docs/assets/boards/tof-r2-both-white.webp"><img src="docs/assets/boards/tof-r2-both-white.webp" width="200" alt="独立 ToF R2 正面测距传感器与背面四芯插座" /></a></td>
  </tr>
</table>

| 板卡 | 作用与配置 |
| --- | --- |
| **HAT** | 连接 ZERO 3W 与舵机总线，提供供电、通信和音频接口。 [接口与线序](https://kissqy.github.io/Microduck-kissqy/build/wiring.html#hat-wiring) |
| **HUB V3** | 通过 AMP2.0 接口分接电池供电和舵机总线，板载 1000 µF 电容，缓冲舵机启动时的电压波动。 |
| **躯干 IMU** | 独立测量躯干姿态。成品已烧录 FT6，装在仓库配套的打印电池仓上可沿用作者标定。 |
| **香蕉取电板** | 双香蕉插针从 NP-F550 电池取电，配套线从 AMP2.0 接口直插 HUB V3，免焊。<br>[安装与接线](hardware/BANANA-POWER.md) · [原理图与 PCB](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) |
| **鸭脖集成板** | 固定在两只颈部舵机背面，线束集中从侧面引出，转头、抬头时不易夹线。 设计参考 [lxm 的颈部舵机连接板](https://github.com/lxm/microduck-maker/tree/main/tools/neck-interconnect)。 [装配图解](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#neck-board) · [R6 工程](hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2) |
| **自锁开关香蕉板** | 电池留在仓内即可开关整机电源。双香蕉插针从 NP-F550 取电，按下按键接通供电，再按一次断电。[自锁开关实机演示](https://kissqy.github.io/Microduck-kissqy/build/face.html#banana-switch-demo)。 |
| **LED 鸭脸板 M4** | 七色补光可调亮度，状态灯显示电量、联网、主控和视频传输。正面 ToF 测前方距离，背面 IMU 感知头部姿态，一根 4P 线即可连接原有 HAT。 [鸭脸专题与安装图解](https://kissqy.github.io/Microduck-kissqy/build/face.html#board) |
| **ToF&nbsp;R2&nbsp;·&nbsp;VL53L5CX** | 普通鸭脸也能用上 **8×8 分区测距**。这块独立小板能同时测量前方 64 个区域的距离，判断障碍物的方向和远近。四芯线直插 HAT J5，**免焊接，即插即用**。 |

**配套成品线束可直插，免焊装配。** 选择成品 HAT／IMU／HUB V3、配套成品线与香蕉取电板，板卡和取电线束可直接插接。

[硬件工程与制作说明](hardware/README.md) · [HUB V3 完整工程](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2) · [自焊 IMU 固件与烧录](hardware/IMU-FIRMWARE.md) · [IMU 手工制作视频](https://www.bilibili.com/video/BV1qapz6PERs/)

---

## 中文中控与 AI

机器人中控用于连接和标定实机、查看反馈、执行运动及维护固件。当前软件界面为中文，教程按实际按钮和操作流程说明。

| 功能 | 可以做什么 |
| --- | --- |
| **连接与标定** | ZERO 3W 刷机与热点配网、查找 IP、舵机零位与方向、关节及 IMU 标定。 |
| **运动与反馈** | 实时 3D 姿态、关节／IMU 反馈、实体手柄与网页操控。 |
| **摄像头与视觉** | IMX219 摄像头、局域网 WebRTC 视频、按需拍照识别。 |
| **中文 AI 交互** | 通过豆包服务进行中文语音对话、音色与角色配置，并调用已有动作。 |
| **系统维护** | 配套固件升级、Wi-Fi 管理及设备状态查看。 |

**实机标定与升级用电脑中控。** 升级后，手机浏览器在同一网络打开 `http://鸭鸭的IP:8091`，即可独立操控、查看视频和使用 AI。 [图文使用教程：配网、找 IP、标定与操作](https://kissqy.github.io/Microduck-kissqy/build/start.html#downloads) · [遥控器配对与操作图（V365）](https://kissqy.github.io/Microduck-kissqy/build/start.html#gamepad-pairing)

[中控操作教程](https://kissqy.github.io/Microduck-kissqy/build/start.html) · [V340 更新说明与手机连接图解](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) · [最新版中控发布说明](https://github.com/kissqy/Microduck-kissqy/releases/latest)

<sub>训练预览使用模拟数据，不连接实机。中文 AI 需自行配置对应服务的凭据，并保持 ZERO 能够访问服务；不是本地离线大模型。</sub>


---

## 训练自己的动作

**独立强化学习训练中控用于自训新动作或学习训练流程。** 正常复刻与日常使用，可直接使用配套现成模型。

选择任务与配方，观察训练队列和奖励曲线，在仿真中评估检查点，再导出 ONNX 模型做实机验证。先跑通配套参考配置，再一次验证一个新变量。

[训练中控 R1.5.27 指南](microduck-hd1910/training-console/README.zh-CN.md) · [训练中控在线演示](https://kissqy.github.io/Microduck-kissqy/build/advanced.html#training-console) · [下载训练中控](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip)

<sub>训练任务和配方不等于每个动作都已完成长训与实机验收；具体权重、来源与展示范围见[模型来源清单](microduck-hd1910/docs/MODEL-PROVENANCE.md)。</sub>


---

## 使用范围与授权

**非本仓库方案的硬件，不保证与本项目兼容。** 请以本仓库发布的 HAT、IMU、HUB 为准。更换板卡、舵机或改动机械结构时，请重新核对兼容性。

本仓库未授权任何商业组织。商业使用请先[联系作者](docs/assets/purchase-wechat-qr.jpg)，并遵守[分项许可](LICENSE)。

- **原创软件与自训模型：** 明确适用本项目个人非商业条款的原创中控、工具、文档及 HD1910 自训模型，仅供个人学习、研究与非商业使用；商业／组织用途须书面授权。
- **原创板卡设计：** 作者享有权利的原创设计与工程资料限个人非商业复刻；商业复制生产、销售或集成须事先取得书面授权。见[板卡设计许可](hardware/LICENSE)。
- **官方与第三方内容：** 包括作者已按 Apache 发布的适配代码在内，其余内容遵循各自许可；不因本页介绍改变原有许可证。

[软件与自训模型权利说明](microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.md) · [模型来源清单](microduck-hd1910/docs/MODEL-PROVENANCE.md) · [个人非商业许可](microduck-hd1910/LICENSES/Personal-NonCommercial.txt) · [第三方说明](microduck-hd1910/docs/THIRD-PARTY.md)

### 作者记录与交流

这是作者基于官方 Microduck 完成的个人复刻与开发项目，包含 AI 辅助编程。希望这些资料帮你少走弯路，让自己的小鸭动起来。欢迎 Star、交流和反馈。[作者的学习记录](docs/AUTHOR-JOURNEY.md)

[常见问题](docs/MICRODUCK-FAQ.md) · [历史问题与 PR 归档](docs/GitHub-Issues-PR-Archive-20261116.md)

<a id="feetech-certificate"></a>
<table align="center">
  <thead>
    <tr>
      <th align="center" width="33%">❤️ 支持作者</th>
      <th align="center" width="33%">💬 联系作者</th>
      <th align="center" width="33%">📜 飞特特约合作博主证明</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td align="center" valign="middle"><a href="https://github.com/user-attachments/assets/49054608-65ba-41d6-b3f1-a97941976c4b"><img src="https://github.com/user-attachments/assets/49054608-65ba-41d6-b3f1-a97941976c4b" width="180" alt="支持作者的二维码" /></a></td>
      <td align="center" valign="middle"><a href="docs/assets/purchase-wechat-qr.jpg"><img src="docs/assets/purchase-wechat-qr.jpg" width="166" alt="联系作者微信二维码" /></a></td>
      <td align="center" valign="middle"><a href="docs/assets/feetech-kissqy-certificate.webp"><img src="docs/assets/feetech-kissqy-certificate.webp" width="169" alt="飞特为 Microduck-kissqy 项目作者 kissqy 出具的特约合作博主证明" /></a></td>
    </tr>
  </tbody>
</table>
<p align="center"><sub>点击图片查看原图</sub></p>
