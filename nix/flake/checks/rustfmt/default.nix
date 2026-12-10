{
  findutils,
  rustfmt,
  stdenvNoCC,
  workspace,
}:
stdenvNoCC.mkDerivation {
  name = "rustfmt";
  src = workspace.source;
  nativeBuildInputs = [
    findutils
    rustfmt
  ];
  buildPhase = ''
    find crates -type f -name '*.rs' -exec rustfmt --check --edition 2024 {} +
  '';
  installPhase = ''
    touch "$out"
  '';
}
