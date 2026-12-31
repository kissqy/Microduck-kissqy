# kissqy 署名变更

[专题页](https://kissqy.github.io/Microduck-kissqy/topics/credits.html) · [固定存档](https://github.com/kissqy/Microduck-kissqy/tree/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31) · [补丁节选](https://github.com/kissqy/Microduck-kissqy/blob/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31/commit-lines.json) · [原文与校验值](https://github.com/kissqy/Microduck-kissqy/blob/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31/source-excerpts.json) · [SHA-256 清单](https://github.com/kissqy/Microduck-kissqy/blob/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31/SHA256SUMS)

下列脚本记录限于公开源码，未核验成品镜像。

## 删除来源文件 · R1 底图说明写有 kissqy

**fanhao375/microduck-replica**　镜像构建脚本

**写入来源**　[kissqy-r1-v112.sh · 115–117](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/tools/radxa/kissqy-r1-v112.sh#L115-L117)

```text
cat > "$R/etc/microduck-v112-image.txt" <<NOTE
本卡由 microduck-replica tools/radxa/kissqy-r1-v112.sh 从 kissqy Public Image R1 改出（$(date -u +%F)）。
原包 sha256: $R1_SHA
```

**列入删除队列**　[apply-rootfs.sh · 799、824](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/apply-rootfs.sh#L799-L824)

```text
STEP="删除另一个作者的服务和名字"
# … 省略第 800–823 行 …
queue_delete "$ROOT/etc/microduck-v112-image.txt"
```

这份说明由该项目的 R1 转换脚本写入。构建脚本会在文件存在时删除它，软件来源文档仍注明 kissqy。

[步骤原文](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/apply-rootfs.sh#L799) · [删除队列](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/apply-rootfs.sh#L511-L516) · [执行删除](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/apply-rootfs.sh#L878-L880) · [保留的来源](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/docs/%E8%BD%AF%E4%BB%B6%E6%9D%A5%E6%BA%90%E4%B8%8E%E6%88%91%E4%BB%AC%E7%9A%84%E6%94%B9%E5%8A%A8.md#L11-L12)

## 修改 10 处来源标签 · 「kissqy 社区」改为「社区」

**fanhao375/microduck-replica**　2026-10-23

**改前**　[pretrained_models.json · 464–465](https://github.com/fanhao375/microduck-replica/blob/f8e199d79bdca5725d934d938b675227b96c0aab/software/training-studio/training_studio/pretrained_models.json#L464-L465)

```text
    "source_label": "kissqy 社区",
    "author": "kissqy",
```

**改后**　[pretrained_models.json · 464–465](https://github.com/fanhao375/microduck-replica/blob/c1b0d08fdf0d808cefd18ddf17065452502befa7/software/training-studio/training_studio/pretrained_models.json#L464-L465)

```text
    "source_label": "社区",
    "author": "kissqy",
```

10 个 V167 模型的来源标签都做了相同修改。作者字段、来源链接和许可保留，详情页仍显示 kissqy。

[提交 c1b0d08f](https://github.com/fanhao375/microduck-replica/commit/c1b0d08fdf0d808cefd18ddf17065452502befa7) · [10 处改动原文](https://github.com/kissqy/Microduck-kissqy/blob/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31/commit-lines.json) · [详情页作者](https://github.com/fanhao375/microduck-replica/blob/c1b0d08fdf0d808cefd18ddf17065452502befa7/software/training-studio/web/pretrained.js#L27-L37) · [来源与许可](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/training-studio/training_studio/pretrained_models.json#L484-L487)

## 文件名去掉 kissqy · 左踢模型内容未变

**MHDuck/microduck**　2026-12-01

**改前**　[robotd.toml · 161](https://github.com/MHDuck/microduck/blob/d27c058a8ec3cc79b44b2e5f8b582edd0e8e2011/deploy/robotd.toml#L161)

```text
kick_left = "/opt/robot/daemon/current/policies/kick_left_kissqy.onnx"
```

**改后**　[robotd.toml · 161](https://github.com/MHDuck/microduck/blob/291b15d34d570dcbc6f48a540cae69d91ff327cf/deploy/robotd.toml#L161)

```text
kick_left = "/opt/robot/daemon/current/policies/kick_left_net.onnx"
```

改名前后与 kissqy 原件均为 795,426 字节，SHA-256 相同。右踢模型内有来源链接，左踢条目未见出处，请补充。

[改名提交 291b15d3](https://github.com/MHDuck/microduck/commit/291b15d34d570dcbc6f48a540cae69d91ff327cf) · [kissqy 原件](https://github.com/kissqy/Microduck-kissqy/blob/26c750cea75fdf9e98d90c25674e29f0c385f5bf/microduck-hd1910/firmware/policies/kick_left/policy.onnx) · [左踢条目](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/README.md#L93-L96) · [模型校验记录](https://github.com/kissqy/Microduck-kissqy/blob/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31/source-excerpts.json)

## 发行检查 · 检测到 kissqy 时触发断言

**Animan-AI/DuckBuddy**　R16

**程序检查**　[build-r16-from-r15.sh · 92–93](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/build-r16-from-r15.sh#L92-L93)

```text
banned = bytes.fromhex("6b6973737179")
assert banned not in data.lower(), "robotd contains forbidden legacy identifier"
```

十六进制值解码为 kissqy。这两行检查 robotd，不执行删除。项目首页和 Rust 源码仍注明 kissqy。

[构建检查](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/build-r16-from-r15.sh#L92-L93) · [打包检查](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/pack-r16-upgrade.sh#L183-L188) · [升级检查](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/upgrade-to-r16.sh#L479-L482) · [首页致谢](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/README.md#L203) · [源码署名](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/duck-control/src/feetech.rs#L162-L165)

## 校验存档

[固定提交 d37bb137](https://github.com/kissqy/Microduck-kissqy/tree/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31)　·　[校验方法](https://github.com/kissqy/Microduck-kissqy/blob/d37bb137ed6dd2afd7dcdef8a295ccbfb137f425/docs/attribution/2026-12-31/README.md)

SHA256SUMS 文件的 SHA-256 为 `ed027b47c663e751fa4456487405792bdef970a65c5346c285e6acf8778a4e7e`。

**[kissqy/Microduck-kissqy](https://github.com/kissqy/Microduck-kissqy)**　基于 Pollen Robotics Microduck 的飞特 HD1910 复刻项目，提供配套板卡、动作模型和中控。

[软件与板卡来源](https://github.com/kissqy/Microduck-kissqy/blob/33dc072157bed6295e03c21960445e17d2b94f83/microduck-hd1910/docs/THIRD-PARTY.md#L11-L22) · [模型来源与哈希](https://github.com/kissqy/Microduck-kissqy/blob/614b34fe3a388236b7f4f64e6f6245569d19dd59/microduck-hd1910/docs/MODEL-PROVENANCE.md#L30-L49) · [打印件来源](https://github.com/kissqy/Microduck-kissqy/blob/33dc072157bed6295e03c21960445e17d2b94f83/hardware/3d-print-frankenduck/README.md#L63-L65)

## 项目引用与致谢

2026-12-31　·　GitHub 30 星及以上　·　按星数排序

| 项目 | 署名与出处 | 对照文件 |
| --- | --- | --- |
| [fanhao375/microduck-replica](https://github.com/fanhao375/microduck-replica/tree/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8) · ★ 2,058 | 感谢注明 R1 镜像、V164 运行时和 10 个模型的来源。 | [R1 镜像与 V164 运行时](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/docs/%E8%BD%AF%E4%BB%B6%E6%9D%A5%E6%BA%90%E4%B8%8E%E6%88%91%E4%BB%AC%E7%9A%84%E6%94%B9%E5%8A%A8.md#L9-L16) · [模型作者与许可](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt#L7-L15) · [文件删减说明](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt#L23-L30) · [kissqy 模型清单](https://github.com/kissqy/Microduck-kissqy/blob/614b34fe3a388236b7f4f64e6f6245569d19dd59/microduck-hd1910/docs/MODEL-PROVENANCE.md#L15-L28) |
| [joeynyc/awesome-microduck](https://github.com/joeynyc/awesome-microduck/tree/14e85d2556cdf168f8898564eab9982db53f1ce8) · ★ 254 | 感谢收录 Microduck-kissqy 并附项目链接。 | [项目条目](https://github.com/joeynyc/awesome-microduck/blob/14e85d2556cdf168f8898564eab9982db53f1ce8/readme.md#L492) · [模型来源说明](https://github.com/joeynyc/awesome-microduck/blob/14e85d2556cdf168f8898564eab9982db53f1ce8/readme.md#L377) |
| [Animan-AI/DuckBuddy](https://github.com/Animan-AI/DuckBuddy/tree/a91975d4cc347eb415f040a408c7cd2595c6471f) · ★ 116 | 感谢在项目说明和源码中注明 kissqy。 | [项目致谢](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/README.md#L203) · [V313 控制参数](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/duck-control/src/feetech.rs#L162-L165) · [训练参考](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/training/bam/params/hd1910/README.md#L9) · [kissqy 适配来源](https://github.com/kissqy/Microduck-kissqy/blob/33dc072157bed6295e03c21960445e17d2b94f83/microduck-hd1910/training-console/NOTICE.md#L9-L11) |
| [AiBoBoMaker/MicroDuck-BoBoRedesign](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/tree/ca57235b657712c150c2d0e9a61b112835a6a65a) · ★ 40 | 感谢列明外壳、HAT、IMU 和固件的来源。 | [参考项目](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/README.md#L24-L28) · [HAT 说明](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/02-PCB/02-HAT/README.md#L9) · [IMU 说明](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/02-PCB/01-IMU/README.md#L9) · [kissqy 原工程](https://github.com/kissqy/Microduck-kissqy/blob/02a8548d86d9bdcc04047c0ef8b706432cee6a59/hardware/README.md#L13-L16) |
| [jyg9/microduck-community-kit](https://github.com/jyg9/microduck-community-kit/tree/07f12f01f82a6fc0942eab052f1de048f67e98f6) · ★ 31 | 感谢在协议文档和源码注释中注明 FT6 参考来源。 | [协议对照](https://github.com/jyg9/microduck-community-kit/blob/07f12f01f82a6fc0942eab052f1de048f67e98f6/firmware/v1/docs/imu_to_dxl_protocol.md#L1749) · [数据格式](https://github.com/jyg9/microduck-community-kit/blob/07f12f01f82a6fc0942eab052f1de048f67e98f6/firmware/v1/src/telem_pack.c#L18-L22) · [采样逻辑](https://github.com/jyg9/microduck-community-kit/blob/07f12f01f82a6fc0942eab052f1de048f67e98f6/firmware/v1/src/dev.c#L698-L709) · [kissqy 实现](https://github.com/kissqy/Microduck-kissqy/blob/33dc072157bed6295e03c21960445e17d2b94f83/microduck-hd1910/firmware/firmware/imu-source/src/ft_imu.c#L30-L50) |

## 文件对照

**fanhao375/microduck-replica**　构建脚本对训练材料另有检查，模型说明列出了镜像中删减的文件。

[训练资料检查](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/apply-rootfs.sh#L1600-L1610) · [删减说明](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt#L23-L30)

**Animan-AI/DuckBuddy**　hd1910_actuator.py 与我方同一文件。文件头注明 fanhao375，我方许可明确排除此文件。

[训练脚本](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/training/r16_skills/hd1910_actuator.py#L1-L6) · [我方同名文件](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/training-console/training/hd1910_actuator.py#L1-L6) · [适用范围](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/training-console/LICENSE#L5-L8)

**AiBoBoMaker/MicroDuck-BoBoRedesign**　HAT 和 IMU 两份工程分别与我方 2026 年 10 月 15 日版文件的 Git blob 一致。

[HAT 工程](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/02-PCB/02-HAT/Microduck-kissqy-HAT_REVA_SCH_2026-10-15.epro2) · [我方 HAT 原件](https://github.com/kissqy/Microduck-kissqy/blob/02a8548d86d9bdcc04047c0ef8b706432cee6a59/hardware/ProPrj_HAT_REVA_SCH_2026-10-15.epro2) · [IMU 工程](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/02-PCB/01-IMU/MicroDuck-kissqy-imu_to_dxl-2026-10-15.epro2) · [我方 IMU 原件](https://github.com/kissqy/Microduck-kissqy/blob/02a8548d86d9bdcc04047c0ef8b706432cee6a59/hardware/ProPrj_imu_to_dxl_RevA_V1_2026-10-15.epro2)

[专题页](https://kissqy.github.io/Microduck-kissqy/topics/credits.html) · [文件校验清单](evidence-2026-12-31.json) · [补充出处](https://github.com/kissqy/Microduck-kissqy/issues/new?title=%E6%9D%A5%E6%BA%90%E8%A1%A5%E5%85%85%20%C2%B7%20)
