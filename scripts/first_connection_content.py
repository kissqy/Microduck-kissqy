"""One short first-connection reference, shared by wiring and operation pages."""
from pathlib import Path
import re

CONSOLE='https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip'

START='<!-- shared-first-connection:start -->'
END='<!-- shared-first-connection:end -->'

def render_first_connection(filename='start.html'):
    if filename == 'wiring.html':
        network = '按<a href="start.html#network">配网说明</a>连接鸭子的热点，在配网页选择家庭 5 GHz Wi-Fi，并设置自己的系统登录密码。'
        account = '填写鸭子的地址、自己的系统账号和密码'
        wiring_link = 'target="_self" href="#'
    else:
        network = '手机连接热点 <code>Microduck-kissqy</code>（密码 <code>12345678</code>），打开 <code>http://10.42.0.1:8088</code>，填写家庭 5 GHz Wi-Fi，并设置自己的 radxa 系统登录密码。'
        account = '填写 <code>radxa@自己的IP</code> 和系统登录密码'
        wiring_link = 'href="wiring.html#'
    return START+f'''<details class="content-foldout" id="first-connect"><summary data-en="First connection · system card, Wi-Fi and SSH">首次连接准备：系统卡、配网与 SSH</summary><div class="foldout-content"><ol><li>将 R4 系统镜像刷入 TF 卡并装入 ZERO，首次启动等待初始化。</li><li>{network}</li><li>电脑与鸭子连同一网络。在路由器设备列表找鸭子的 IP；已安装新版中控服务后，也可从蓝牙名称 <code>kissqy 当前IP</code> 读取，无需蓝牙配对。</li><li>将 V490 中控完整解压到新目录。Windows 运行 <code>start.cmd</code>，macOS 或 Linux 运行 <code>bash app/start.command</code>；{account}，再点击连接。</li></ol><p>连接后，按<a {wiring_link}servo-numbering-photo">舵机编号</a>和<a {wiring_link}wiring">硬件测试</a>图解操作。整机装好后，再完成关节标定、IMU 核对与首次行走。</p><div class="actions"><a class="btn primary" href="{CONSOLE}" data-en="Download V490 console ZIP ↓">下载 V490 中控 ZIP ↓</a><a class="btn" href="https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz" data-en="Download R4 system image">下载 R4 系统镜像</a><a class="btn" href="start.html#network">完整配网与连接说明</a></div><p class="small"><a href="https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb" data-en="V490 console · Baidu Drive · code emqb">V490 中控网盘 · 提取码 emqb</a> · <a href="https://pan.baidu.com/s/1QfAkOznJJiBTF9Yud40Fdw?pwd=k9wc" data-en="R4 image · Baidu Drive · code k9wc">R4 镜像网盘 · 提取码 k9wc</a></p></div></details>'''+END

def sync_first_connection(root):
    for filename in ('wiring.html','start.html'):
        path=Path(root)/'docs/build'/filename
        source=path.read_text()
        if START not in source or END not in source:
            raise RuntimeError('Missing shared connection section: '+str(path))
        path.write_text(re.sub(re.escape(START)+'.*?'+re.escape(END),lambda _:render_first_connection(filename),source,flags=re.S))
