# Gitee 中文同步

日常只在 `kissqy/Microduck-kissqy` 的 `main` 分支维护内容。每次推送后可在 [Gitee 中文同步](https://github.com/kissqy/Microduck-kissqy/actions/workflows/gitee-zh.yml) 查看结果。

- GitHub 保留多语言。Gitee 更新中文首页、教程、资源及其他发生变化的代码和文件。源码中的运行时语言资源、许可声明和历史版本归档保留原样。
- 国内版已有独立的图文教程、站内锚点、视频和群码。更新版本时，请在 GitHub 中文 README 的下载区把每项直链、网盘和提取码放在同一行，保持现有格式。更换群码时将新图放在 `docs/assets/`，同时改图片链接和有效期。
- 发布或编辑 GitHub 正式版后，同步该标签的中文说明并附 GitHub 下载地址。草稿、预发布、删除事件和附件文件不自动同步。Gitee 附件继续手动上传。
- 首次以两站已经人工对齐的 R4 / V490 为起点，后续根据 Gitee 的 `.gitee/github-main` 记录增量合并。请保留此文件。每次只在 Gitee 当前主分支上追加提交，不推送 GitHub 历史和标签。

## 手动补跑

打开上面的工作流，选择 **Run workflow** 和 `main`。标签留空会检查并补齐仓库改动。勾选预览可以只看变更清单，填写标签并勾选预览则只比较对应发行说明。单独补发或更新说明时，填写一个已发布的 GitHub 正式版标签，并关闭预览。该操作只处理相应发行版，不改动附件。

## 维护

GitHub 仓库的 [Actions 密钥](https://github.com/kissqy/Microduck-kissqy/settings/secrets/actions) 使用 `GITEE_TOKEN`。仅授权 Gitee 的 `kissqy/microduck-kissqy` 仓库和项目操作，保留平台必选权限。不要把密钥写入仓库或运行日志。更换密钥后手动补跑一次。

两站并发修改时，先检查最新的 Gitee 提交。如果新提交没有内容冲突，重新运行即可。若日志明确报告同一段冲突，请合并国内版需要保留的内容再重试。同步中断时会保留上次成功的进度。

离线回归测试可在项目根目录执行下列命令。

```sh
python3 -B -m unittest discover -s scripts/gitee_sync -v
```
