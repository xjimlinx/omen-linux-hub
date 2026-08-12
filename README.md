# Omen Linux Hub

HP OMEN 笔记本的 Linux 控制工具（[OmenCtl](https://github.com/yunusemreyl/OmenCtl) 的 Rust 重写）。

深色玻璃质感 GUI + 系统托盘 + 后台守护进程，控制风扇、性能模式、CPU 降压与温度。

## ✨ 已实现功能

### 命令行（`omenctl`）
- `omenctl` — 启动 GUI
- `omenctl info` — 系统信息、风扇模式/RPM、电源模式、温度
- `omenctl temp` — CPU/GPU 温度
- `omenctl dump` — 硬件能力报告
- `omenctl fan <max|auto|custom>` — 风扇模式
- `omenctl power <performance|balanced|power-saver>` — 性能模式

### 守护进程（`omenctld`，root）
- D-Bus 接口：`com.yyl.hpmanager.fan / power / platform / mux`
- **Omen 键监听**（evdev 键码 148/149）→ 按 Omen 键自动启动 GUI
- CPU 降压（MSR 0x150）与 TCC 温度限制（MSR 0x1a2）
- 核心电压读取（MSR 0x198）

### GUI（GTK4，8 个页面）
- **仪表盘**：CPU/GPU/内存使用率圆环（圆环颜色标识）+ 温度 + 快捷操作
- **风扇**：模式切换 + 实时 RPM/温度 + 系统信息
- **电源**：性能模式 + CPU 降压 + 温度限制
- **灯效**：RGB 驱动状态检测
- **键盘**：PrtSc/F1 修复 + Omen 键宏命令
- **MUX**：显卡信息与模式（需硬件 MUX）
- **应用配置**：应用名登记（自动切换未完整实现）
- **设置**：主题（仅深色）、语言（仅中文）、诊断信息、关于

### 系统集成
- **系统托盘**（ksni / StatusNotifierItem）：左键单击恢复窗口、右键菜单、tooltip 显示温度/风扇
- **最小化到托盘**：关闭窗口隐藏而非退出
- 深色玻璃主题 + Omen 品红→红渐变品牌色

### 硬件支持
- 60+ OMEN / Victus / Desktop 板卡能力数据库
- 温度传感器（coretemp 优先，acpitz 虚高已排除）
- NVIDIA GPU 温度/使用率（nvidia-smi fallback）

## ⚠️ 当前限制（未实现 / 做不到）

| 功能 | 状态 |
|------|------|
| **语言切换** | ❌ 界面硬编码中文，暂不支持多语言（无 i18n） |
| **颜色/主题自定义** | ❌ 仅深色主题，不支持切换浅色或自定义颜色 |
| RGB 键盘灯效控制 | ❌ 仅检测驱动状态，完整分区/动画控制未实现（需 hp-rgb-lighting 驱动） |
| 风扇曲线拖拽 | ❌ 仅模式切换（auto/max/custom），无曲线编辑器 |
| 应用配置自动切换 | ❌ 仅登记应用名，启动监听/自动切换未实现 |
| 功耗限制 PL1/PL2 | ❌ 未实现 |
| GPU 降压 | ❌ 仅 CPU core 降压 |

## 📦 安装

```bash
git clone https://github.com/xjimlinx/omen-linux-hub.git
cd omen-linux-hub
sudo ./install.sh
```

`install.sh` 会：
1. 编译 release 二进制（源码未变则跳过）
2. 安装 `omenctl` + `omenctld` 到 `/usr/local/bin`
3. 安装 systemd 服务 `omenctld.service`
4. 安装应用菜单入口（显示为 "Omen Linux Hub"）
5. 清理旧版 OmenCtl（Python）残留

### 依赖
- Rust 工具链（cargo）
- GTK4 开发库（`gtk4`、`libadwaita`）
- `msr` 内核支持（降压功能，内核通常内置）

## 🚀 使用

```bash
# 启动 GUI（含托盘）
omenctl

# 命令行控制
omenctl info
omenctl fan max
omenctl power performance

# CPU 降压（需 root daemon 运行中，GUI 电源页操作）
sudo modprobe msr          # 若 msr 未内置
```

## 🏗️ 架构

```
omenctl (GUI + CLI)
   │  D-Bus
   ▼
omenctld (root daemon)
   ├── fan     — pwm1_enable 控制 + platform_profile fallback
   ├── power   — platform_profile + MSR 降压/温度
   ├── platform — DMI/系统信息 + Omen 键监听
   └── mux     — GPU 模式
```

## 📄 许可

GPL-3.0-or-later

## 🙏 致谢

- 原作者 [yunusemreyl](https://github.com/yunusemreyl)（[OmenCtl](https://github.com/yunusemreyl/OmenCtl)）
- Rust 重写：xjimlinx
