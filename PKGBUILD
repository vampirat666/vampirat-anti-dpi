# PKGBUILD for vampirat
# Arch Linux package build file for yay installation

pkgname=vampirat
pkgver=0.1.0
pkgrel=1
pkgdesc="Console interface for zapret2 with cross-platform strategy discovery"
arch=('x86_64' 'aarch64')
url="https://github.com/yourusername/vampirat-anti-dpi"
license=('MIT')
depends=(
    'rust'
    'cargo'
    'zapret2'  # Optional: install zapret2 as dependency
)
makedepends=(
    'rust'
    'cargo'
)
provides=('vampirat-anti-dpi')
conflicts=('vampirat-anti-dpi')
source=(
    "$pkgname-$pkgver.tar.gz::https://github.com/yourusername/vampirat-anti-dpi/archive/v$pkgver.tar.gz"
)
sha256sums=('SKIP')

build() {
    cd "$pkgname-$pkgver"
    
    # Build with cargo
    cargo build --release --frozen
    
    # Move binary to appropriate location
    install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
    
    # Install documentation
    install -d "$pkgdir/usr/share/doc/$pkgname"
    install -m644 README.md "$pkgdir/usr/share/doc/$pkgname/"
    install -m644 LICENSE "$pkgdir/usr/share/doc/$pkgname/"
    
    # Install man page (if exists)
    if [[ -f "man/$pkgname.1" ]]; then
        install -Dm644 "man/$pkgname.1" "$pkgdir/usr/share/man/man1/$pkgname.1"
    fi
}

package() {
    # Already handled in build()
    :
}

# Optional: Post-install script
post_install() {
    echo "vampirat-anti-dpi installed successfully!"
    echo "Run 'vampirat-anti-dpi help' for usage information."
    echo ""
    echo "To install zapret2:"
    echo "  yay -S zapret2"
    echo ""
    echo "To discover strategies:"
    echo "  vampirat-anti-dpi search"
    echo ""
}

# Optional: Post-remove script
post_remove() {
    echo "vampirat-anti-dpi removed successfully!"
}
