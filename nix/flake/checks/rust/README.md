# Rust

The check that builds every crate of the default members of the workspace for the host and runs
every test through nextest. The driver builds for the firmware alone, so the package `driver`
builds it and the check `clippy` reads it.
