# kissqy 署名变更 · 2026-12-31 存档

[阅读关键证据](https://kissqy.github.io/Microduck-kissqy/topics/credits.html#names) · [来源文件与行号](source-excerpts.json) · [提交与补丁原行](commit-lines.json) · [SHA-256](SHA256SUMS)

- `source-excerpts.json` 保存 30 份源码和文档的 82 处原文、逐段校验值、原文件 Git blob 与 SHA-256，以及 6 条模型文件记录。每个链接都指定了当时核对的提交。模型仅保存校验信息和相关来源字段。
- `commit-lines.json` 保存 11 次提交的父提交、时间、相关路径及 39 行补丁节选。文件改名见 `291b15d3` 的 `previous_filename` 和 `changes`。补丁只选取相关行，未将跨版本对照伪装成单次修改。
- 脚本说明其执行条件下的行为。未运行第三方刷机脚本或逐份核验发行镜像。记录不判断作者意图。

## 如何复核

在本目录运行 `python3 verify.py`，或运行 `sha256sum -c SHA256SUMS`。请从固定提交获取原始清单，使用 LF 换行。离线校验只能检查存档是否一致，不能单独证明来源或时间。

如果本机已有包含相应提交的完整 Git 仓库，还可直接比较 Git 对象。以下命令不会检出分支或运行被核查仓库的代码。

```sh
python3 verify.py --repo fanhao375/microduck-replica /path/to/microduck-replica
python3 verify.py --repo MHDuck/microduck /path/to/microduck
python3 verify.py --repo Animan-AI/DuckBuddy /path/to/DuckBuddy
python3 verify.py --repo kissqy/Microduck-kissqy /path/to/Microduck-kissqy
```

原文及补丁节选归相应项目的原作者所有，出处、提交号及文件路径随记录保存。
