#!/usr/bin/env bash
# 把 duckwebd（duckphone 的 Rust 后端）装到板子上并启动。
#
#   ./install.sh                 # 本机就是板子（duck@…）时直接装到 /opt/duckphone
#   ./install.sh duck@192.168.110.240   # 从电脑推到板子
#   DUCKWEBD_BIN=/path/to/duckwebd ./install.sh duck@…   # 指定已编译的二进制
#
# 只做三件事：同步静态页、装二进制与 systemd 单元、打印地址与配对码。
# 不改 robotd 配置，不动机器人源码；卸载就是 `systemctl disable --now duckphone`。
# 回滚到 Python：把单元里的 ExecStart 改回
#   /usr/bin/python3 /opt/duckphone/server.py --static /opt/duckphone/static
set -euo pipefail

TARGET="${1:-}"
DEST=/opt/duckphone
UNIT=duckphone.service          # what it is called once installed
UNIT_SRC=systemd/$UNIT          # where it lives in this directory
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FIRMWARE="$(cd "$HERE/.." && pwd)"

BIN="${DUCKWEBD_BIN:-}"
if [[ -z "$BIN" ]]; then
  for candidate in \
    "$FIRMWARE/target/aarch64-unknown-linux-gnu/release/duckwebd" \
    "$FIRMWARE/../.build/firmware/bin/duckwebd"; do
    if [[ -f "$candidate" ]]; then
      BIN="$candidate"
      break
    fi
  done
fi
if [[ -z "$BIN" || ! -f "$BIN" ]]; then
  echo "找不到 duckwebd 二进制。" >&2
  echo "先交叉编译：cd firmware && cargo board -p duckwebd" >&2
  echo "或：bash tools/build-firmware.sh（产物在 .build/firmware/bin/duckwebd）" >&2
  exit 1
fi

run() {
  if [[ -n "$TARGET" ]]; then
    ssh "$TARGET" "$@"
  else
    bash -lc "$*"
  fi
}

echo "==> 使用二进制：$BIN"
echo "==> 准备 /etc/duckphone"
# 单元里 ReadWritePaths=/etc/duckphone，路径不存在 systemd 会直接拒绝启动；
# ProtectSystem=full 也不允许它自己创建 /etc 下的目录。
run "sudo install -d -o duck -g duck -m 700 /etc/duckphone"

if [[ -n "$TARGET" ]]; then
  echo "==> 同步到 $TARGET:$DEST"
  ssh "$TARGET" "sudo mkdir -p $DEST/static && sudo chown \$(id -u):\$(id -g) $DEST $DEST/static"
  # 只同步页面与文档；旧的 server.py 等 Python 文件留在板上，便于回滚。
  rsync -a --delete --exclude 'design/' "$HERE"/static/ "$TARGET:$DEST/static/"
  rsync -a "$HERE"/README.md "$HERE"/README.en.md "$TARGET:$DEST/"
  scp -q "$BIN" "$TARGET:/tmp/duckwebd"
  run "sudo install -m 755 /tmp/duckwebd $DEST/duckwebd && rm -f /tmp/duckwebd"
  rsync -a "$HERE/$UNIT_SRC" "$TARGET:/tmp/$UNIT"
  run "sudo install -m 644 /tmp/$UNIT /etc/systemd/system/$UNIT"
  # 设计原型单独拷一份进 static，手机上就能评审（纯静态假数据，不连机器人）
  if [[ -f "$HERE/design/prototype.html" ]]; then
    ssh "$TARGET" "mkdir -p $DEST/static/design"
    rsync -a "$HERE/design/prototype.html" "$TARGET:$DEST/static/design/prototype.html"
  fi
else
  echo "==> 安装到 $DEST"
  sudo mkdir -p "$DEST/static"
  sudo rsync -a --delete --exclude 'design/' "$HERE"/static/ "$DEST/static/"
  sudo cp -a "$HERE"/README.md "$HERE"/README.en.md "$DEST/"
  sudo install -m 755 "$BIN" "$DEST/duckwebd"
  sudo install -m 644 "$HERE/$UNIT_SRC" "/etc/systemd/system/$UNIT"
  if [[ -f "$HERE/design/prototype.html" ]]; then
    sudo mkdir -p "$DEST/static/design"
    sudo install -m 644 "$HERE/design/prototype.html" "$DEST/static/design/prototype.html"
  fi
fi

# `enable --now` on an already-running unit is a no-op, so a redeploy would keep
# serving the old process until someone rebooted. Restart explicitly.
echo "==> 启动"
run "sudo systemctl daemon-reload && sudo systemctl enable $UNIT >/dev/null && sudo systemctl restart $UNIT && sleep 1.5 && systemctl --no-pager --lines=0 status $UNIT"

echo
echo "==> 地址"
run "hostname -I | tr ' ' '\n' | grep -E '^[0-9]+\.' | sed 's|^|  http://|; s|\$|:8001/|'"
echo
echo "==> 访问方式"
echo "  默认不需要配对码，手机连同一个 Wi-Fi 直接打开上面的地址即可。"
echo "  设计原型（评审用，假数据）：上面的地址后面换成 design/prototype.html"
run "sudo cat /etc/duckphone/token 2>/dev/null | sed 's/^/  配对码（仅在加 --auth 启动时才需要）：/'"
echo
echo "回滚到 Python：编辑 /etc/systemd/system/$UNIT，把 ExecStart 改为"
echo "  /usr/bin/python3 $DEST/server.py --static $DEST/static"
echo "然后 sudo systemctl daemon-reload && sudo systemctl restart $UNIT"
