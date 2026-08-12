#!/usr/bin/env bash
# Install the Rust omenctl CLI + omenctld daemon.
# Also disables the legacy Python hpm-* microservices.
set -euo pipefail

GREEN='\033[0;32m'; CYAN='\033[0;36m'; NC='\033[0m'
step() { echo -e "${CYAN}==>${NC} $*"; }
ok()   { echo -e "${GREEN}✓${NC} $*"; }

if [ "$EUID" -ne 0 ]; then
    echo "需要 root 权限: sudo $0"
    exit 1
fi

step "检查是否需要重新编译..."
NEED_BUILD=0
if [ ! -f target/release/omenctl ] || [ ! -f target/release/omenctld ]; then
    NEED_BUILD=1
elif [ -n "$(find src Cargo.toml Cargo.lock -newer target/release/omenctl -print -quit 2>/dev/null)" ]; then
    NEED_BUILD=1
fi

if [ "$NEED_BUILD" = "1" ]; then
    step "构建 release 二进制..."
    cargo build --release
else
    ok "release 二进制已是最新，跳过编译"
fi

step "安装二进制..."
install -Dm755 target/release/omenctl  /usr/local/bin/omenctl
install -Dm755 target/release/omenctld /usr/local/bin/omenctld
ok "omenctl + omenctld -> /usr/local/bin"

step "安装 systemd 服务..."
install -Dm644 omenctld.service /etc/systemd/system/omenctld.service

step "安装应用菜单入口..."
install -Dm644 omen-linux-hub.desktop /usr/share/applications/omen-linux-hub.desktop
update-desktop-database /usr/share/applications 2>/dev/null || true
ok "应用菜单显示为 Omen Linux Hub"

step "彻底删除 Python 版 daemon（hpm-* 微服务）..."
for svc in hpm-fan hpm-power hpm-platform hpm-mux hpm-rgb; do
    systemctl stop "$svc.service" 2>/dev/null || true
    systemctl disable "$svc.service" 2>/dev/null || true
    rm -f "/etc/systemd/system/$svc.service"
    ok "已删除 $svc"
done

# 删除 Python daemon 代码、GUI 和可执行文件
rm -rf /usr/libexec/hp-manager
rm -rf /usr/share/hp-manager
rm -f /usr/bin/hp-manager /usr/bin/hp-manager-uninstall /usr/bin/omen /usr/bin/omen-tray
rm -f /usr/share/applications/com.yyl.hpmanager.desktop
# 删除 Python 版的配置目录（Rust 版不使用 /etc/hp-manager）
rm -rf /etc/hp-manager
ok "已删除 Python 版代码、可执行文件与配置"

# 更新旧的 Omen 键绑定 desktop 文件的显示名
_uhome=$(getent passwd "${SUDO_USER:-}" 2>/dev/null | cut -d: -f6)
if [ -n "$_uhome" ] && [ -f "$_uhome/.local/share/applications/omen-command-center.desktop" ]; then
    sed -i 's/^Name=OmenCtl$/Name=Omen Linux Hub/' "$_uhome/.local/share/applications/omen-command-center.desktop" 2>/dev/null || true
    # 更新 KDE 快捷键显示名
    if command -v kwriteconfig6 &>/dev/null; then
        sudo -u "$SUDO_USER" kwriteconfig6 --file kglobalshortcutsrc --group 'omen-command-center.desktop' --key '_k_friendly_name' 'Omen Linux Hub' 2>/dev/null || true
        sudo -u "$SUDO_USER" qdbus6 org.kde.kglobalaccel /kglobalaccel org.kde.KGlobalAccel.reloadConfig 2>/dev/null || true
    fi
fi

step "启动 Rust daemon..."
systemctl daemon-reload
systemctl enable omenctld.service
systemctl restart omenctld.service
ok "omenctld 已重启（加载最新二进制）"

echo ""
ok "安装完成！测试:"
echo "    omenctl info"
echo "    omenctl fan auto"
echo "    omenctl power balanced"
