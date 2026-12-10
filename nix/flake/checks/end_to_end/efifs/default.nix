{
  fetchgit,
  pkgsCross,
  stdenv,
  which,
}:
let
  compiler = pkgsCross.mingw-msvcrt-x86_64.buildPackages.gcc;
  binutils = pkgsCross.mingw-msvcrt-x86_64.buildPackages.binutils;
in
stdenv.mkDerivation {
  pname = "efifs";
  version = "1.13";
  src = fetchgit {
    url = "https://github.com/pbatard/efifs";
    rev = "v1.13";
    fetchSubmodules = true;
    hash = "sha256-M/qsjugpQGIeHK2JLWzUvmlcYxvpONrT/R01QopXA0w=";
  };
  nativeBuildInputs = [
    compiler
    binutils
    which
  ];
  postPatch = ''
    patch --directory=grub --strip=1 < 0001-GRUB-fixes.patch
    patch --directory=gnu-efi --strip=1 < 0001-gnu-efi-fixes.patch
  '';
  enableParallelBuilding = false;
  makeFlags = [
    "ARCH=x64"
    "CROSS_COMPILE=x86_64-w64-mingw32-"
  ];
  installPhase = ''
    install -D --target-directory="$out/lib/efifs" src/*.efi
  '';
}
