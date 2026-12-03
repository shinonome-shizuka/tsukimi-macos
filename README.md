# Tsukimi for macOS

[![LINUX DO](https://img.shields.io/badge/LINUX-DO-F3B341?style=flat)](https://linux.do/)

这是 [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) 的非官方 macOS 版本，由 Codex 移植，可在 Mac 上连接 Emby 服务器并播放媒体。Tsukimi 客户端和 Mutsumi 播放器来自上游，本分支的改动列在下方。

## 下载与安装

**仅在 Apple Silicon Mac（macOS 27.3）上测试过。** 当前发布包为 arm64，使用 ad hoc 签名，未经 Apple 公证。

1. 使用安装在 `/opt/homebrew` 的 Homebrew 安装运行依赖：

   ```sh
   brew install mpv gstreamer gtk4 libadwaita adwaita-icon-theme
   ```

2. 从 [macOS Release](https://github.com/shinonome-shizuka/tsukimi-macos/releases/latest) 下载 `Tsukimi-26.11.1-macos.3-arm64.zip`，解压后将 `Tsukimi.app` 拖入「应用程序」。

从源码打包时需要 Meson、Ninja 和 sassc。运行 `scripts/build-macos-local.sh` 会获取与 Homebrew 版本匹配的 GTK 源码，编译带全屏合成修复的应用内动态库。

## 本分支的改动

- **视频播放**：Mutsumi 示例和 Tsukimi 客户端在 macOS 上通过 GtkGLArea 和 libmpv 渲染视频。隔离了依赖 Wayland、DMA-BUF 和 X11 的代码，并修复了开始播放时的丢帧问题。
- **HTTP 代理**：可在账号设置中指定代理地址，供 Emby API 请求和播放器加载媒体时使用。
- **播放器界面**：在 macOS 上隐藏 Linux 专用的 GPU 后端选项，调整播放列表和高级设置侧栏的排版。
- **剧集详情与图标**：修复从单集进入详情页时可能漏载的剧集背景图，平滑背景遮罩并对齐播放和收藏按钮。应用包补齐了编辑等操作使用的图标。
- **浏览和选集**：搜索结果采用竖版海报瀑布流，首页 Library 使用横版入口。收藏页会随收藏状态更新。剧集支持在分组内切换排序，续看时自动定位到对应季、分组和集。
- **应用打包**：新增 [macOS 打包脚本](scripts/build-macos-local.sh)，将可执行文件、Tsukimi 应用图标、界面资源、翻译和设置打包为 `Tsukimi.app`。

## 上游 README 原文

以下保留移植起点的英文 README，包括上游项目截图、Linux 安装说明、许可与致谢。[查看上游原文（7dbc627）](https://github.com/tsukinaha/tsukimi/blob/7dbc627dce6dc6261971c6e789d18c29cb7428b0/README.md)

<details>
<summary>Tsukimi upstream README (English)</summary>

# tsukimi
A simple third-party Jellyfin client for Linux.

> We use wl-proxy for mpv gpu-next vo embedding, you can find the embedder [here](https://github.com/MutsumiUniverse/Mutsumi). We also made a local player [Fughetta](https://github.com/MutsumiUniverse/Fughetta) using this embedder.

<p align="left">
    <a href="https://matrix.to/#/#tsukimi:matrix.org"><img alt="Matrix" src="https://img.shields.io/badge/Matrix-%23tsukimi-7aa2f7?style=flat&logo=matrix&logoColor=white"></a>
    <a href="https://t.me/tsukimi_frying_crab"><img alt="Telegram" src="https://img.shields.io/badge/Telegram-Group-7dcfff?style=flat&logo=telegram&logoColor=white"></a>
    <a href="https://github.com/tsukinaha/tsukimi/wiki"><img alt="Wiki" src="https://img.shields.io/badge/GitHub-Wiki-bb9af7?style=flat&logo=github&logoColor=white"></a>
    <a href="https://hosted.weblate.org/engage/tsukimi"><img alt="Translations" src="https://img.shields.io/badge/Weblate-Translations-9ece6a?style=flat&logo=weblate&logoColor=white"></a>
    <a href="https://github.com/tsukinaha/tsukimi/blob/main/LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0-f7768e?style=flat&logo=gnu&logoColor=white"></a>
    <a href="https://flathub.org/apps/details/moe.tsuna.tsukimi"><img alt="Flathub" src="https://img.shields.io/badge/Flathub-Release-7aa2f7?style=flat&logo=flathub&logoColor=white"></a>
</p>

## Screenshots
<div align="center">
 <img src="./docs/tsukimi1.png"/>
</div>
<div align="center">
 <img src="./docs/tsukimi2.png"/>
</div>
<div align="center">
 <img src="./docs/tsukimi3.png"/>
</div>

## Installation

<a href="https://flathub.org/apps/details/moe.tsuna.tsukimi">
<img
    src="https://flathub.org/assets/badges/flathub-badge-i-en.svg"
    alt="Download Tsukimi on Flathub"
    width="240px"
    height="80px"
/>
</a>

### Native Packages
[![Packaging status](https://repology.org/badge/vertical-allrepos/tsukimi.svg)](https://repology.org/project/tsukimi/versions)

### Fedora
```bash
sudo dnf copr enable walker874/tsukimi
sudo dnf install tsukimi
```

### Arch Linux
```bash
# AUR release (https://aur.archlinux.org/packages/tsukimi-bin)
paru -S tsukimi-bin

# AUR latest commit (https://aur.archlinux.org/packages/tsukimi-git)
paru -S tsukimi-git

# archlinuxcn repo https://github.com/archlinuxcn/repo/blob/master/archlinuxcn/tsukimi/PKGBUILD
sudo pacman -Syu tsukimi

# archlinuxcn repo https://github.com/archlinuxcn/repo/blob/master/archlinuxcn/tsukimi-git/PKGBUILD
sudo pacman -Syu tsukimi-git
```

### AOSC OS
```bash
sudo oma install tsukimi
```

### Gentoo Linux
```bash
sudo eselect repository enable gentoo-zh
sudo emerge --sync gentoo-zh
sudo emerge --ask media-video/tsukimi
```

### Nix
`tsukimi` is available in nixpkgs since 24.11.

## MPV Config
[MPV-manual#files](https://mpv.io/manual/master/#files)

## Contributing
Please follow the [contribution guide](./CONTRIBUTING.md) to learn how to
start contributing to Tsukimi.

## Disclaimer
The developers of this application do not have any affiliation with the content providers available.

## License
tsukimi is licensed under the [GPLv3](https://www.gnu.org/licenses/gpl-3.0.html) license.

Thanks to open-source projects like GNOME Music, Fractal, and Clapper—we referenced a lot from them during development, and everyone who contributed code or translations!

### Credits
- [GTK4-RS](https://github.com/gtk-rs/gtk4-rs)
- [MPV](https://github.com/mpv-player/mpv)
- [Adwaita](https://gitlab.gnome.org/GNOME/libadwaita/)

<sup>
Fonts used in screenshots: <a href="https://github.com/lxgw/LxgwWenKai-Screen">LXGW WenKai Screen</a>
<br />
Anime in screenshots: <a href="https://goodbyelara.com/">さよならララ</a>
</sup>

</details>
