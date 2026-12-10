# Workspace

The workspace of Cargo as the packages and the checks build it: the source with `Cargo.toml`,
`Cargo.lock` and `crates` alone, so a change of a document or of a Nix file never rebuilds a crate,
and the lock file that fixes every dependency.
