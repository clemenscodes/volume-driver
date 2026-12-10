# Checks

The checks of the flake, which `nix flake check` runs, each a derivation that builds only where
the repository passes it.

| Check | What it refuses |
|---|---|
| `rust` | a test of a crate that fails, run by nextest, or a crate that does not build |
| `clippy` | a lint of clippy in a crate, with every lint of `all` and `pedantic` denied |
| `rustfmt` | a file of Rust that rustfmt would change |
| `end_to_end` | a disk image that lvm2 reads otherwise than intended, or a driver that does not let OVMF read and start files from a logical volume through its own FAT driver and through a driver of EfiFs |
