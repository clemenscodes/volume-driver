# Firmware compilation

What Cargo needs to build a crate for the target `x86_64-unknown-uefi` with nixpkgs alone, shared
by the package `driver` and the check `clippy`. The rustc of nixpkgs ships the standard library for
the host alone, so Cargo builds `core`, `alloc` and `compiler_builtins` for the target itself with
`-Zbuild-std`, with the feature `compiler-builtins-mem` for `memcpy` and its kin:

- `RUSTC_BOOTSTRAP=1` admits the unstable flag on the stable compiler.
- `__CARGO_TESTS_ONLY_SRC_ROOT` points Cargo to `rustPlatform.rustLibSrc`, the source of the
  standard library of the same compiler.
- `dependencies` joins the crates of `Cargo.lock` with the crates that the source of the standard
  library vendors, and `configuration` is the configuration of Cargo that replaces crates.io with
  them, so the build needs no network.
- `lld-link` of LLVM links the image, with `/subsystem:efi_boot_service_driver`, so the image is a
  driver and not an application.

No toolchain from outside nixpkgs takes part.
