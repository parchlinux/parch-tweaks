# Maintainer: Parch Linux Team <team@parchlinux.com>

pkgname=parch-tweaks
pkgver=0.2.0
pkgrel=1
pkgdesc='Configuration tool for Parch Linux'
arch=('x86_64')
url='https://github.com/parchlinux/parch-tweaks'
license=('AGPL-3.0-or-later')
depends=('gtk4' 'libadwaita' 'pacman' 'polkit' 'git')
optdepends=(
    'zsh: Zsh shell setups'
    'neovim: Neovim configurations'
    'emacs: Emacs configurations'
    'parch-mcp: enable the Parch MCP server for AI coding agents'
)
makedepends=('cargo' 'git')
source=("git+https://github.com/parchlinux/parch-tweaks.git")
b2sums=('SKIP')

prepare() {
    cd "$pkgname"
    cargo fetch --locked --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
    cd "$pkgname"
    cargo build --frozen --release --bin parch-tweaks
}

check() {
    cd "$pkgname"
    cargo test --frozen --release -p parch-core
}

package() {
    cd "$pkgname"

    install -Dm755 "target/release/parch-tweaks" "$pkgdir/usr/bin/parch-tweaks"

    install -Dm644 "data/parch-tweaks.desktop" "$pkgdir/usr/share/applications/parch-tweaks.desktop"
    install -Dm644 "data/icons/parch-tweaks.svg" "$pkgdir/usr/share/icons/hicolor/scalable/apps/parch-tweaks.svg"
    install -Dm644 "data/parch-tweaks.metainfo.xml" "$pkgdir/usr/share/metainfo/parch-tweaks.metainfo.xml"
    install -Dm644 "LICENSE" "$pkgdir/usr/share/licenses/parch-tweaks/LICENSE"

    install -d "$pkgdir/usr/share/parch-tweaks/mcp"
    install -Dm644 data/mcp/README.md "$pkgdir/usr/share/parch-tweaks/mcp/README.md"
    install -Dm644 data/mcp/codex.toml "$pkgdir/usr/share/parch-tweaks/mcp/codex.toml"
    install -Dm644 data/mcp/claude-code.json "$pkgdir/usr/share/parch-tweaks/mcp/claude-code.json"
    install -Dm644 data/mcp/antigravity.json "$pkgdir/usr/share/parch-tweaks/mcp/antigravity.json"
    install -Dm644 data/mcp/opencode.json "$pkgdir/usr/share/parch-tweaks/mcp/opencode.json"
}
