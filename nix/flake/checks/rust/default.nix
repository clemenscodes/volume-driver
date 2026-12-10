{
  cargo-nextest,
  rustPlatform,
  workspace,
}:
rustPlatform.buildRustPackage {
  pname = "rust";
  version = "0.1.0";
  src = workspace.source;
  cargoLock.lockFile = workspace.lock_file;
  nativeCheckInputs = [ cargo-nextest ];
  useNextest = true;
  installPhase = ''
    touch "$out"
  '';
}
