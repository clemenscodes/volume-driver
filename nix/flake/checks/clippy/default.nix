{
  clippy,
  firmware_compilation,
  rust,
}:
let
  inherit (builtins) concatStringsSep;
  inherit (firmware_compilation) configuration variables;
  arguments = concatStringsSep " " firmware_compilation.arguments;
in
rust.overrideAttrs (
  attributes:
  variables
  // {
    pname = "clippy";
    nativeBuildInputs = attributes.nativeBuildInputs ++ [ clippy ];
    buildPhase = ''
      cargo clippy --all-targets --offline --frozen -- --deny warnings
      mkdir --parents .cargo
      cat > .cargo/config.toml <<'END'
      ${configuration}
      END
      cargo clippy ${arguments} --package volume_presentation_driver \
        -- --deny warnings
    '';
    doCheck = false;
  }
)
