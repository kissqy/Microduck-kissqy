# Microduck 署名红黑榜

**2026-12-31** · [专题页](https://kissqy.github.io/Microduck-kissqy/topics/credits.html) · [证据清单](evidence-2026-12-31.json) · [提交补充或更正](https://github.com/kissqy/Microduck-kissqy/issues/new?title=%E7%BD%B2%E5%90%8D%E6%A0%B8%E6%9F%A5%E8%A1%A5%E5%85%85%E6%88%96%E6%9B%B4%E6%AD%A3%20%C2%B7%20)

开源不是抄袭的借口。欢迎复刻和改进。使用他人的代码、模型、图纸或照片时，请写明作者、原始链接、版本和改动，按相应许可保留声明，也让只拿到发行包的人能找到出处。

本页只记录具体版本中可以复查的事实。未找到署名仅限列明的文件和范围，不推定主观恶意、商业使用或侵权。

本期记录 2 项具体署名缺口、6 个署名示例、2 组发行规则、4 项许可提示及 18 条其他来源说明。未确认任何项目存在主观恶意。

## 黑榜 · 具体文件的署名缺口

原件或网络参数可以复核，但在对应文件及主要说明中没有找到完整出处。只列所查版本的缺项，已发现的署名一并展示。

### [MHDuck/microduck](https://github.com/MHDuck/microduck/tree/6a2ba6b548ea7d067d72e6832ea81a96cbc69354)

左踢文件更名后，使用说明缺少出处

左踢文件与 kissqy 的 kick_left 完全相同，均为 795,426 字节。首次提交的文件名含 kissqy，当天改为 net，之后另存为 v2.9。现行配置启用了 v2.9。中英文首页和左踢文件本身未见对应署名，首页提醒读者另查模型许可。

起身文件 standup_v4.4.onnx 还包含与我方 walk 9599 相同的四层权重、偏置及两组归一化数值。10 组共 791,584 字节，归一化数组形状有变化。模型内未见 kissqy 署名。完整文件不同，无法确定传递路径。

右踢文件内部保留了我方左踢模型与许可链接，并说明使用左右镜像变换。右踢已有署名。现有证据只能确认文件更名及上述说明缺口，无法证明故意。

| 北京时间（2026 年） | 可核对的提交 |
|---|---|
| 10 月 12 日 | [我方已有相同左踢权重](https://github.com/kissqy/Microduck-kissqy/commit/26c750cea75fdf9e98d90c25674e29f0c385f5bf) |
| 12 月 1 日 14:18 | [新增 kick_left_kissqy.onnx](https://github.com/MHDuck/microduck/commit/44958ebf013c8abb529f37de5d69ce4980cf5f8d) |
| 12 月 1 日 17:33 | [改名为 kick_left_net.onnx](https://github.com/MHDuck/microduck/commit/291b15d34d570dcbc6f48a540cae69d91ff327cf) |
| 12 月 29 日 | [增加同内容的 kick_left_v2.9.onnx](https://github.com/MHDuck/microduck/commit/8117139c787e424a9c28cf71cc33f232be8ddf9f) |
| 12 月 30 日 | [删除旧的 net 文件](https://github.com/MHDuck/microduck/commit/51e8d6afc628a8fc61f4f46a154ceedbb5637f67) |

整文件 SHA-256　`ee0376c927044cdece056ba1d3e6eac77b3e02ee3f701f1feb437c183ed39a6d`

建议在模型列表和分发目录补列左踢及起身所用网络的实际来源、许可与修改说明，保留右踢已有的来源记录。

[原配置](https://github.com/MHDuck/microduck/blob/44958ebf013c8abb529f37de5d69ce4980cf5f8d/deploy/robotd.toml#L161) · [改名后配置](https://github.com/MHDuck/microduck/blob/291b15d34d570dcbc6f48a540cae69d91ff327cf/deploy/robotd.toml#L161) · [v2.9 配置](https://github.com/MHDuck/microduck/blob/8117139c787e424a9c28cf71cc33f232be8ddf9f/deploy/robotd.toml#L164) · [模型列表](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/README.md#L87-L98) · [致谢和许可](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/README.md#L379-L397) · [英文说明](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/README.en.md#L84-L88) · [当前配置](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/deploy/robotd.toml#L159-L167) · [左踢文件](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/policies/kick_left_v2.9.onnx) · [我方左踢](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/policies/kick_left/policy.onnx) · [原始 SHA-256](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/policies/kick_left/manifest.json#L142) · [起身文件](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/policies/standup_v4.4.onnx) · [我方行走](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/policies/walk/policy.onnx) · [右踢内嵌署名](https://github.com/MHDuck/microduck/blob/6a2ba6b548ea7d067d72e6832ea81a96cbc69354/policies/kick_right_v2.9.onnx) · [右踢指向的许可](https://github.com/kissqy/Microduck-kissqy/blob/c31e446f629bd3ccb4e57dc6e00705fee57dbc29/microduck-hd1910/firmware/policies/LICENSE)

### [tommywu052/MircoDuck_Runtime](https://github.com/tommywu052/MircoDuck_Runtime/tree/17f7f53bc684cc19648dc93e3a019598810e3131)

捡物模型有校验值，未找到对应作者说明

repaired/ground_pick.onnx 与我方捡物模型逐字节相同，均为 795,476 字节。示例配置使用该文件。来源表列出本地导出路径，所核对的 NOTICE、模型说明、映射表和文件元数据中未找到这份捡物权重对应的 kissqy 署名。

同目录坐站模型也与我方一致。随附的上游说明写明 Kissqy SitStand，功能文档将其哈希与本仓库文件对应。坐站不计入缺项。捡物原文件本身也没有作者字段，无法据此判定对方删除过署名。

整文件 SHA-256　`b14e3a8b56ddbb8d2d831e727774a168c8f5b00194e3e431ae7593a840498c69`

建议在 policies/README.md 和来源表中逐项补齐捡物模型的来源、适用许可与修改情况。

[捡物文件](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/policies/repaired/ground_pick.onnx) · [我方捡物](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/policies/ground_pick/policy.onnx) · [两个哈希](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/policies/manifest.json#L107-L125) · [我方哈希](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/verification/v167/arm64-models.json#L20-L31) · [路径映射](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/docs/source-map.json#L1928-L1934) · [示例配置](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/config/robotd.example.toml#L107-L113) · [项目声明](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/NOTICE.md#L8-L20) · [策略目录](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/policies/README.md#L7-L14) · [坐站署名](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/policies/seated/UPSTREAM-README-zh-TW.md#L15) · [坐站对应关系](https://github.com/tommywu052/MircoDuck_Runtime/blob/17f7f53bc684cc19648dc93e3a019598810e3131/docs/FEATURES.zh-TW.md#L40)

## 红榜 · 值得参考的署名做法

从文件清单、历史版本到改动记录，这些做法方便使用者找回上游。入选只评价列出的做法。

### [lxm/microduck-maker](https://github.com/lxm/microduck-maker/tree/13806fef73985a175b192bd06a1b4c20a785b138)

标定组件逐件记录来源

公开列出引用文件、固定提交和 11 项 SHA-256，并为第三方依赖和几何模型保留单独说明。

[来源与改动](https://github.com/lxm/microduck-maker/blob/13806fef73985a175b192bd06a1b4c20a785b138/THIRD_PARTY_NOTICES.md#L23-L32) · [逐文件清单](https://github.com/lxm/microduck-maker/blob/13806fef73985a175b192bd06a1b4c20a785b138/tools/calibrator/static/source-manifest.json#L2-L15) · [模型说明](https://github.com/lxm/microduck-maker/blob/13806fef73985a175b192bd06a1b4c20a785b138/THIRD_PARTY_NOTICES.md#L34-L41)

### [snoopy3921/microduck-cdc](https://github.com/snoopy3921/microduck-cdc/tree/e97fc3de44e8c91d87c871fb4721889fd5d87346)

区分离线测试与实机使用

迁移测试记录写明我方提交、取件方式、用途与许可，明确没有把这些测试样本当作实机部署证据。

[迁移记录](https://github.com/snoopy3921/microduck-cdc/blob/e97fc3de44e8c91d87c871fb4721889fd5d87346/firmware/duck-control/tests/fixtures/MIGRATION-PROVENANCE.md#L3-L29) · [测试数据](https://github.com/snoopy3921/microduck-cdc/blob/e97fc3de44e8c91d87c871fb4721889fd5d87346/firmware/robotd/test-data/MIGRATION-PROVENANCE.md#L3-L9) · [权重许可](https://github.com/snoopy3921/microduck-cdc/blob/e97fc3de44e8c91d87c871fb4721889fd5d87346/firmware/policies/LICENSE)

### [lucienxxxxxx/mircoduck-lew](https://github.com/lucienxxxxxx/mircoduck-lew/tree/a8fe485783384a38ee4a243508d1e503a3b4ad0a)

中控、固件和自有改动分开列出

保留 R17 V167 中控来源，区分原创中控和上游 Rust 的许可，注明修改范围。

[署名与改动](https://github.com/lucienxxxxxx/mircoduck-lew/blob/a8fe485783384a38ee4a243508d1e503a3b4ad0a/NOTICE.md#L3-L12) · [固定版本](https://github.com/lucienxxxxxx/mircoduck-lew/blob/a8fe485783384a38ee4a243508d1e503a3b4ad0a/docs/PROVENANCE.md#L6-L11)

### [Ley-WL/microduck-observer](https://github.com/Ley-WL/microduck-observer/tree/4a2fef65509c5c82968a25712fc070a330824945)

行走策略有版本和历史记录

walk.onnx 与我方行走模型一致。README、适配文档和历史元数据均有来源记录。收录文件不等于当前默认启用。

[主页署名](https://github.com/Ley-WL/microduck-observer/blob/4a2fef65509c5c82968a25712fc070a330824945/README.md#L224-L231) · [上游提交](https://github.com/Ley-WL/microduck-observer/blob/4a2fef65509c5c82968a25712fc070a330824945/backend-rust/DUCKLINK.md#L26-L32) · [历史来源](https://github.com/Ley-WL/microduck-observer/blob/a81c5cd8e4d4b5fda2484950d683340f7d210ad0/models/xgoduck_walk.metadata.json#L51-L69)

### [STAMONI/DriveLab](https://github.com/STAMONI/DriveLab/tree/a4b478860a5f7cacc7b3b79bca56e275faa951dc)

上游工程与二次修改分列

保留原工程目录，说明中控版本与改动范围，分别列出上游工程和第三方许可。

[目录与改动](https://github.com/STAMONI/DriveLab/blob/a4b478860a5f7cacc7b3b79bca56e275faa951dc/README.md#L13-L16) · [许可说明](https://github.com/STAMONI/DriveLab/blob/a4b478860a5f7cacc7b3b79bca56e275faa951dc/README.md#L126-L127)

### [max-physical-lab/duck-sim](https://github.com/max-physical-lab/duck-sim/tree/850816fe45d623faeb078320f435d1cf0a5f9e91)

仿真代码与策略权重分别说明

在 NOTICE 中将 HD1910 部署契约和模型对应到 kissqy，并在策略目录附上许可。

[分项记录](https://github.com/max-physical-lab/duck-sim/blob/850816fe45d623faeb078320f435d1cf0a5f9e91/NOTICE.md#L3-L11) · [随附许可](https://github.com/max-physical-lab/duck-sim/blob/850816fe45d623faeb078320f435d1cf0a5f9e91/policy/LICENSE#L1-L17)

## 发行核查 · 脚本怎样处理作者名

以下项目已有公开署名。构建脚本限制某些位置出现标识，不能据此认定删署名，均不列入黑榜。

### [Animan-AI/DuckBuddy](https://github.com/Animan-AI/DuckBuddy/tree/a91975d4cc347eb415f040a408c7cd2595c6471f)

R16 的三份脚本检查 kissqy 标识

镜像构建、升级打包和升级校验脚本共五处将 6b6973737179 解码为 kissqy。检查涉及 robotd、部分配置和脚本、文件名等。打包时的文本检查跳过 ONNX 内容。R14 与 R16 的两个配置键也发生更名。

README 和训练参数说明均致谢 kissqy。训练适配脚本与本仓库同一文件，其中保留 fanhao375 的来源注释，我方许可也明确排除该脚本。公开检查规则不能证明已发布镜像删掉了许可或署名。

建议区分运行参数与作者署名，公开发行包内的第三方声明路径。

[镜像检查](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/build-r16-from-r15.sh#L92-L93) · [配置检查值](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/build-r16-from-r15.sh#L235) · [扫描范围](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/build-r16-from-r15.sh#L259-L263) · [打包检查](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/pack-r16-upgrade.sh#L81-L82) · [文本例外](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/pack-r16-upgrade.sh#L183-L188) · [升级校验](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/upgrade-to-r16.sh#L479-L482) · [R14 键名](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r14/duck-model#L22) · [R16 键名](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/deploy/opi-image/r16/duck-model#L22) · [主页致谢](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/README.md#L203) · [训练致谢](https://github.com/Animan-AI/DuckBuddy/blob/a91975d4cc347eb415f040a408c7cd2595c6471f/training/bam/params/hd1910/README.md#L9) · [对方脚本](https://github.com/Animan-AI/DuckBuddy/blob/2348b507c812dc3dbbc55c37ecf93bc81eab78b5/training/r16_skills/hd1910_actuator.py#L1-L6) · [我方脚本](https://github.com/kissqy/Microduck-kissqy/blob/37adc979da3926a8b8f916f1d6bef331f42b53ba/microduck-hd1910/training-console/training/hd1910_actuator.py#L1-L6) · [排除条款](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/training-console/LICENSE#L5-L8)

### [fanhao375/microduck-replica](https://github.com/fanhao375/microduck-replica/tree/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8)

镜像扫描作者名，明确保留两个署名文件

构建脚本把 kis 和 sqy 拼为 kissqy，扫描镜像内普通文件，含二进制。模型说明.txt 和 payload.json 明确豁免。其他路径命中时构建失败。脚本还要求指定目录不含原使用说明和训练归档。

模型说明写明作者、个人非商业条款和删减内容。早期脚本已豁免模型说明。Nhercar 的适配仓库保留同一上游旧版脚本和说明，合并记录。这些是公开构建规则，未据此推定实际交付情况。

[扫描与两处豁免](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/apply-rootfs.sh#L1494-L1512) · [文件排除](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/apply-rootfs.sh#L1600-L1610) · [模型作者与许可](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt#L7-L18) · [删减说明](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt#L23-L30) · [早期例外](https://github.com/fanhao375/microduck-replica/blob/24a26709712b33c40a766f3ab5912dbea586e449/software/image/apply-rootfs.sh#L1451-L1465) · [来源说明](https://github.com/fanhao375/microduck-replica/blob/de1effb2bcf2e3b6e240a08d84fb3454664fd2f8/docs/%E8%BD%AF%E4%BB%B6%E6%9D%A5%E6%BA%90%E4%B8%8E%E6%88%91%E4%BB%AC%E7%9A%84%E6%94%B9%E5%8A%A8.md#L3-L18) · [适配仓库](https://github.com/Nhercar/adaptation-microduck-replica/blob/285a8717b9ce3bb37733c62d0333defbead9db7e/README.md#L9-L12) · [转载脚本](https://github.com/Nhercar/adaptation-microduck-replica/blob/285a8717b9ce3bb37733c62d0333defbead9db7e/replica-repo/software/image/apply-rootfs.sh#L1480-L1493) · [上游旧版](https://github.com/fanhao375/microduck-replica/blob/b43de55311773bcef311d56bb49df6e69eed9343/software/image/apply-rootfs.sh#L1480-L1493) · [转载署名](https://github.com/Nhercar/adaptation-microduck-replica/blob/285a8717b9ce3bb37733c62d0333defbead9db7e/replica-repo/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt#L7-L15)

## 许可提示 · 已署名，说明仍需核对

这里只核对公开文件中的条款和说法。是否另有授权，须由相关方确认。

### [zelux-Microduck/zelux-policies](https://github.com/zelux-Microduck/zelux-policies/tree/dc8b796841d2e8ce3095102bb196a230cdef3d34)

六份权重已署名，许可正文待补

六份 ONNX 与本仓库 policies 目录的六份权重分别一致，含训练用的 stand。首页给出来源并说明没有自行训练。NOTICE 说明未随附完整授权文本，所查版本未检出我方个人非商业许可全文。

建议按每份模型实际适用的条款附上完整文本及范围。

[模型致谢](https://github.com/zelux-Microduck/zelux-policies/blob/dc8b796841d2e8ce3095102bb196a230cdef3d34/README.md#L7-L11) · [文件清单](https://github.com/zelux-Microduck/zelux-policies/blob/dc8b796841d2e8ce3095102bb196a230cdef3d34/README.md#L15-L34) · [许可说明](https://github.com/zelux-Microduck/zelux-policies/blob/dc8b796841d2e8ce3095102bb196a230cdef3d34/docs/NOTICE#L3-L10) · [策略权重许可](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/policies/LICENSE#L1-L23)

### [shenjin73/microduck-build](https://github.com/shenjin73/microduck-build/tree/f3db56df72cd7aeff0088d81191cbefd6198f593)

中控原件和修改版所在目录未见许可

温度显示修复目录保留了原版、改版及补丁。原版与我方 raw_telemetry.py 内容相同，文档有 Microduck-kissqy 路径和改动说明。该工具目录未见对应许可全文和第三方声明。

建议在工具目录随附适用许可及第三方声明。

[修订说明](https://github.com/shenjin73/microduck-build/blob/f3db56df72cd7aeff0088d81191cbefd6198f593/tools/console-zero-temp/README.md#L41-L60) · [保留原件](https://github.com/shenjin73/microduck-build/blob/f3db56df72cd7aeff0088d81191cbefd6198f593/tools/console-zero-temp/raw_telemetry.py.r17v167.orig) · [同内容原件](https://github.com/kissqy/Microduck-kissqy/blob/be8c106c78d0f72d5685bdf345c9ab61e56a77f0/microduck-hd1910/firmware/console/raw_telemetry.py) · [项目来源](https://github.com/shenjin73/microduck-build/blob/f3db56df72cd7aeff0088d81191cbefd6198f593/working-docs/zero3w-bringup-log.md#L310-L312) · [同期许可](https://github.com/kissqy/Microduck-kissqy/blob/be8c106c78d0f72d5685bdf345c9ab61e56a77f0/microduck-hd1910/firmware/console/LICENSE#L1-L17)

### [AiBoBoMaker/MicroDuck-BoBoRedesign](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/tree/ca57235b657712c150c2d0e9a61b112835a6a65a)

首页的代码许可概括与随附分项条款不一致

首页注明外壳、HAT、IMU 与固件来源，HAT、IMU 两份工程也与本仓库历史文件完全相同。首页把代码与固件概括为 Apache 2.0，后文另有非商业说明。随附许可区分了原创中控、权重和上游 Rust 固件。

建议在首页分别列出代码、权重和硬件的许可。

[项目署名](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/README.md#L24-L28) · [首页许可](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/README.md#L295-L315) · [随附分项许可](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/03-DuckCode/microduck-hd1910/LICENSE#L3-L18) · [IMU 来源](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/02-PCB/01-IMU/README.md#L9) · [HAT 来源](https://github.com/AiBoBoMaker/MicroDuck-BoBoRedesign/blob/ca57235b657712c150c2d0e9a61b112835a6a65a/02-PCB/02-HAT/README.md#L9) · [我方历史工程](https://github.com/kissqy/Microduck-kissqy/blob/02a8548d86d9bdcc04047c0ef8b706432cee6a59/hardware/README.md#L13-L16)

### [Jimzjy/microduck-opi3w](https://github.com/Jimzjy/microduck-opi3w/tree/cf0caff840df72cb9c4d2426ab0808d42509cfb9)

上游许可表需与固定版本逐项对照

已注明使用 kissqy HAT-V5，固件也固定了我方版本。上游表将仓内代码概括为 Apache 2.0，另有模型说明。被引用版本已对原创中控和原有固件分别列出条款。

建议把 Apache 2.0 的描述限定到实际适用的上游部分。

[HAT 与模型](https://github.com/Jimzjy/microduck-opi3w/blob/cf0caff840df72cb9c4d2426ab0808d42509cfb9/docs/00-upstreams.md#L37-L43) · [许可表](https://github.com/Jimzjy/microduck-opi3w/blob/cf0caff840df72cb9c4d2426ab0808d42509cfb9/docs/00-upstreams.md#L58-L62) · [固定版本](https://github.com/Jimzjy/microduck-opi3w/blob/cf0caff840df72cb9c4d2426ab0808d42509cfb9/docs/00-upstreams.md#L74) · [同期分项许可](https://github.com/kissqy/Microduck-kissqy/blob/eccc2fdbbf4c835e12abfa7ae6c93b1b1462fc51/microduck-hd1910/LICENSE#L3-L19)

## 其他记录 · 已找到的来源说明

仅列举可核实的说明，包含参考、复用和接入等不同情况，不代表均分发了原件。

**[13021984978/MicroDuckLab](https://github.com/13021984978/MicroDuckLab/tree/5fd2689bc7a47d6f545b97a35d0d72b576ab7cd6)**　六份同内容权重。源码写明 kissqy，并区分展示的两个动作和仅存放在磁盘的文件。行走文件仍以 alpha_walking 命名，建议单独写明来源。　[来源及分组](https://github.com/13021984978/MicroDuckLab/blob/5fd2689bc7a47d6f545b97a35d0d72b576ab7cd6/microduck_local/src/microduck_local/robots/microduck.py#L158-L177) · [界面标注](https://github.com/13021984978/MicroDuckLab/blob/5fd2689bc7a47d6f545b97a35d0d72b576ab7cd6/microduck_local/src/microduck_local/robots/microduck.py#L184-L207) · [预训练说明](https://github.com/13021984978/MicroDuckLab/blob/5fd2689bc7a47d6f545b97a35d0d72b576ab7cd6/training-stack/software/training-studio/docs/pretrained-and-resources-design.md#L7-L9)

**[howe12/MicroDuck_1910_RL](https://github.com/howe12/MicroDuck_1910_RL/tree/ad711a4fa9905508bc42d7396a24ddda42c6ed3c)**　两份行走参考 JSON 与我方相同。源码明示从 kissqy 权重和归一化参数起步。不能把微调成果计为同一权重文件。　[微调来源](https://github.com/howe12/MicroDuck_1910_RL/blob/ad711a4fa9905508bc42d7396a24ddda42c6ed3c/src/mjlab_microduck/tasks/microduck_kissqy_aligned_hd1910_env_cfg.py#L1-L12) · [奖励配置](https://github.com/howe12/MicroDuck_1910_RL/blob/ad711a4fa9905508bc42d7396a24ddda42c6ed3c/src/mjlab_microduck/tasks/microduck_kissqy_aligned_hd1910_env_cfg.py#L29-L57) · [参考文件](https://github.com/howe12/MicroDuck_1910_RL/blob/ad711a4fa9905508bc42d7396a24ddda42c6ed3c/docs/reference/official-walk-model-info.json) · [训练配置](https://github.com/howe12/MicroDuck_1910_RL/blob/ad711a4fa9905508bc42d7396a24ddda42c6ed3c/docs/reference/official-walk-training-config.json)

**[jlunight/superduck](https://github.com/jlunight/superduck/tree/63f302b1ec94cdb69a8bb28de028fd6f34c84889)**　标定网页保留我方版本、文件标识和本地修改说明。　[来源清单](https://github.com/jlunight/superduck/blob/63f302b1ec94cdb69a8bb28de028fd6f34c84889/handoff-hardware-team/board/calibration-web/ref/source-manifest.json#L2-L27) · [本地改动](https://github.com/jlunight/superduck/blob/63f302b1ec94cdb69a8bb28de028fd6f34c84889/handoff-hardware-team/board/calibration-web/ref/LOCAL-CHANGES.md#L1-L2)

**[janauto/microduck-calibration-guide](https://github.com/janauto/microduck-calibration-guide/tree/da004ce3220ff9b85c8dd465e7bccc83cc2ca50e)**　向导说明从使用者的 V167 本地目录读取依赖，并列明各自来源。　[依赖说明](https://github.com/janauto/microduck-calibration-guide/blob/da004ce3220ff9b85c8dd465e7bccc83cc2ca50e/THIRD_PARTY.md#L3-L8) · [构建逻辑](https://github.com/janauto/microduck-calibration-guide/blob/da004ce3220ff9b85c8dd465e7bccc83cc2ca50e/build.py#L5-L17)

**[XXuQ/microduck-hd1910-train](https://github.com/XXuQ/microduck-hd1910-train/tree/4444c8813cc4cbb6b706944a5593826e4d4d8ded)**　训练包首页明确标出中控来源和 834g 配方改动。　[训练包说明](https://github.com/XXuQ/microduck-hd1910-train/blob/4444c8813cc4cbb6b706944a5593826e4d4d8ded/README.md#L3-L10) · [许可](https://github.com/XXuQ/microduck-hd1910-train/blob/4444c8813cc4cbb6b706944a5593826e4d4d8ded/console/LICENSE)

**[eminem-git/mircoduck--fudan](https://github.com/eminem-git/mircoduck--fudan/tree/c870e5195a237b89737a919dedf6ec211bd57f8d)**　项目子目录保留原项目 README 署名和分项许可。　[原项目说明](https://github.com/eminem-git/mircoduck--fudan/blob/c870e5195a237b89737a919dedf6ec211bd57f8d/microduck-kissqy-main/README.md#L13) · [分项许可](https://github.com/eminem-git/mircoduck--fudan/blob/c870e5195a237b89737a919dedf6ec211bd57f8d/microduck-kissqy-main/microduck-hd1910/LICENSE#L3-L14)

**[winster-bai/microduck-dfrobot](https://github.com/winster-bai/microduck-dfrobot/tree/9ed33a401008d0442a45972a5a852613f301afe4)**　训练常量注释标明 kissqy Training Studio 适配来源。　[适配注释](https://github.com/winster-bai/microduck-dfrobot/blob/9ed33a401008d0442a45972a5a852613f301afe4/src/mjlab_microduck/robot/microduck_constants.py#L188-L198) · [导出说明](https://github.com/winster-bai/microduck-dfrobot/blob/9ed33a401008d0442a45972a5a852613f301afe4/scripts/export_deployment.py#L43-L45)

**[H-river/microduck-camp](https://github.com/H-river/microduck-camp/tree/cdc9ef8340d51fb1e6df0f60a0c4e21bad6a1a24)**　HUB、IMU 两张照片与我方一致，页面注明图片来源。　[图片署名](https://github.com/H-river/microduck-camp/blob/cdc9ef8340d51fb1e6df0f60a0c4e21bad6a1a24/index.html#L252-L263) · [来源链接](https://github.com/H-river/microduck-camp/blob/cdc9ef8340d51fb1e6df0f60a0c4e21bad6a1a24/index.html#L332)

**[makebriker/microduck-assembly-guide](https://github.com/makebriker/microduck-assembly-guide/tree/577828d83dc960af0c6780c75ddb2cf4de351f63)**　装配图旁给出 kissqy 署名和图片链接。　[图片出处](https://github.com/makebriker/microduck-assembly-guide/blob/577828d83dc960af0c6780c75ddb2cf4de351f63/README.zh.md#L233-L249) · [引用说明](https://github.com/makebriker/microduck-assembly-guide/blob/577828d83dc960af0c6780c75ddb2cf4de351f63/LICENSE.md#L11)

**[yilv1982/duck-robot](https://github.com/yilv1982/duck-robot/tree/1a7b1611fdb84af499073705164d888073e69c7b)**　HAT 参考资料写明来源仓库和固定版本。　[工程说明](https://github.com/yilv1982/duck-robot/blob/1a7b1611fdb84af499073705164d888073e69c7b/docs/schematics/kissqy-hat-reva-reference/README.md#L7-L13)

**[jaggerzhong/microduck-hub-board](https://github.com/jaggerzhong/microduck-hub-board/tree/b68c6ff5e45fb392cfebe651cd409e40d0a0764b)**　说明端口和网络设计参考了 kissqy。　[设计参考](https://github.com/jaggerzhong/microduck-hub-board/blob/b68c6ff5e45fb392cfebe651cd409e40d0a0764b/README.md#L118)

**[viniedodo/microduck-3d-viewer](https://github.com/viniedodo/microduck-3d-viewer/tree/3e794b704565c961a38075d6b9be8ca8b76c16a6)**　查看器说明区分了中控几何文件的来源与 Pollen 上游。　[几何来源](https://github.com/viniedodo/microduck-3d-viewer/blob/3e794b704565c961a38075d6b9be8ca8b76c16a6/README.md#L59-L62)

**[aminadav-ai/duckspace](https://github.com/aminadav-ai/duckspace/tree/430098023977c2e965b5ca411ddf7dba361742a5)**　捡物、前滚翻两份同内容模型的文件名保留 kissqy，文档列出项目。　[模型及参考](https://github.com/aminadav-ai/duckspace/blob/430098023977c2e965b5ca411ddf7dba361742a5/README.md#L113-L124)

**[chenshiyilisha/microduck-flat-walk](https://github.com/chenshiyilisha/microduck-flat-walk/tree/d8277650c12fa2f7469959dc2991abcce00f0064)**　行走权重比对文档给出仓库名、路径和校验值。　[行走核对](https://github.com/chenshiyilisha/microduck-flat-walk/blob/d8277650c12fa2f7469959dc2991abcce00f0064/docs/active/microduck-%E7%AC%AC%E4%B8%89%E6%96%B9%E5%BC%80%E6%BA%90HD1910%E7%AD%96%E7%95%A5%E5%8F%AF%E7%94%A8%E6%80%A7%E4%B8%8ESHA%E6%A0%B8%E5%AF%B9-2026-12-25.md#L9-L15)

**[DhruvGoswami10/microduck](https://github.com/DhruvGoswami10/microduck/tree/9f68e968d0349a97e27356a13245a9a99045d507)**　训练转换工具保留 kissqy 名称，日志记录了模型实验。　[转换说明](https://github.com/DhruvGoswami10/microduck/blob/9f68e968d0349a97e27356a13245a9a99045d507/our-duck/training/kissqy_to_ckpt.py#L2-L14) · [实验记录](https://github.com/DhruvGoswami10/microduck/blob/9f68e968d0349a97e27356a13245a9a99045d507/our-duck/RUNLOG.md#L94-L96)

**[Sigmastar-Opensource/microduck](https://github.com/Sigmastar-Opensource/microduck/tree/251f8fd4771f8bdfe4e19b909c783316b2a4e3bf)**　飞特舵机适配说明注明参考 kissqy。　[适配说明](https://github.com/Sigmastar-Opensource/microduck/blob/251f8fd4771f8bdfe4e19b909c783316b2a4e3bf/README_CN.md#L24)

**[Scienceche/microduck-journal](https://github.com/Scienceche/microduck-journal/tree/c6d53f77f3a4e136855694ba14e312fc9d13ccea)**　项目日志说明行走和站立模型来自 kissqy。　[日志](https://github.com/Scienceche/microduck-journal/blob/c6d53f77f3a4e136855694ba14e312fc9d13ccea/README.md#L23)

**[chris-embodied/duckup-models](https://github.com/chris-embodied/duckup-models/tree/ec13191ad2085f8d7189b9b3ca0f2c4956b060ef)**　项目列出捡取、踢球和前滚翻的模型来源。　[权重说明](https://github.com/chris-embodied/duckup-models/blob/ec13191ad2085f8d7189b9b3ca0f2c4956b060ef/README.md#L24-L35)

## 核查方法与限制

2026 年 12 月 31 日以 GitHub 公开仓库为范围，检索 Microduck、HD1910、kissqy、DuckBuddy、机器鸭复刻等词，结合代码引用补充候选。去重后比对 937 个候选仓库的文件树，共 343,568 条文件路径。候选数包含官方上游和检索噪声，不能当作使用本项目的仓库数量。

用 Git blob 标识比对已提交的文件，重名不能证明复用，改名也不会改变同一文件的标识。另对 359 个候选比对公开 R17 包内的策略。对命中项按需查提交历史、README、许可、使用配置、模型元数据和网络参数，排除共同上游、通用协议、第三方依赖及空文件等。

相同哈希能核对内容，不能单独确定最初作者、取得途径或授权关系。张量按 FP32 小端连续字节比较，单列形状与算子，未执行第三方模型或脚本。未穷尽所有分支、压缩包、私有授权、镜像及线下发行物。遗漏可凭固定版本补充。

[仓库分项许可](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/LICENSE#L3-L19) · [策略权重许可](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/policies/LICENSE#L1-L23) · [10 月 12 日许可](https://github.com/kissqy/Microduck-kissqy/blob/26c750cea75fdf9e98d90c25674e29f0c385f5bf/microduck-hd1910/firmware/policies/LICENSE#L1-L17) · [模型来源及适用范围](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/docs/MODEL-PROVENANCE.md#L30-L49) · [分享须知](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/LICENSES/Personal-NonCommercial.txt#L4-L15) · [公开 R17 包](https://github.com/kissqy/Microduck-kissqy/blob/3f11a052235ca2d9f3c95e2fca806b6351d86a66/microduck-hd1910/firmware/console/updates/Microduck-Robotd-FT6-R17.tar.gz)

证据清单保存固定提交、文件路径、Git blob、相关行号、关键摘录和模型数值摘要。文件未做换行转换时，使用 git hash-object 和 sha256sum 可分别复核。整文件 SHA-256 与 Git blob 是两种不同的值。

证据清单 SHA-256　`94970fb2ec4eedd320aea018ad3569efe6a78516f02ec58858b1424bc12d5238`

## 补充与更正

欢迎通过 GitHub Issues 提交仓库、提交号、具体文件和署名位置。请勿公开个人信息、合同或密钥。若有遗漏或结论错误，核对后更正或撤下。补齐说明后可标记为已补正并移出当前黑榜，修订记录通过 Git 保留。请勿骚扰任何项目成员。

[提交补充或更正](https://github.com/kissqy/Microduck-kissqy/issues/new?title=%E7%BD%B2%E5%90%8D%E6%A0%B8%E6%9F%A5%E8%A1%A5%E5%85%85%E6%88%96%E6%9B%B4%E6%AD%A3%20%C2%B7%20) · [查看修订历史](https://github.com/kissqy/Microduck-kissqy/commits/main/docs/attribution/README.md)
