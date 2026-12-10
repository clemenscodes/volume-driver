# Clippy

The check that runs clippy over every target of every crate and refuses every warning, so every
lint of `all` and `pedantic` that the workspace denies fails it. It reads the default members for
the host, then the driver for the target `x86_64-unknown-uefi` with the firmware compilation of the
package `driver`.
