{
  cargo,
  firmware_compilation,
  rustc,
  stdenv,
  workspace,
}:
let
  inherit (builtins) concatStringsSep;
  inherit (firmware_compilation) configuration target variables;
  arguments = concatStringsSep " " firmware_compilation.arguments;
  image_name = "volume_driver_x64.efi";
  crate_name = "volume_presentation_driver";
in
stdenv.mkDerivation (
  variables
  // {
    pname = "volume-driver";
    version = "0.1.0";
    src = workspace.source;
    nativeBuildInputs = [
      cargo
      rustc
    ];
    buildPhase = ''
      mkdir --parents .cargo
      cat > .cargo/config.toml <<'END'
      ${configuration}
      END
      cargo build --release ${arguments} --package ${crate_name}
    '';
    installPhase = ''
      install -D "target/${target}/release/${crate_name}.efi" \
        "$out/lib/volume-driver/${image_name}"
    '';
  }
)
