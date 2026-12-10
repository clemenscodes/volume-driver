{
  lld,
  runCommand,
  rustPlatform,
  workspace,
}:
let
  inherit (rustPlatform) rustLibSrc importCargoLock;
  crate_dependencies = importCargoLock { lockFile = workspace.lock_file; };
  dependencies = runCommand "firmware-dependencies" { } ''
    mkdir "$out"
    for crate in ${crate_dependencies}/* ${rustLibSrc}/vendor/*; do
      crate_name=$(basename "$crate")
      if [ ! -e "$out/$crate_name" ]; then
        ln -s "$crate" "$out/$crate_name"
      fi
    done
  '';
  configuration = ''
    [source.crates-io]
    replace-with = "firmware-dependencies"

    [source.firmware-dependencies]
    directory = "${dependencies}"
  '';
in
{
  inherit configuration;
  target = "x86_64-unknown-uefi";
  variables = {
    RUSTC_BOOTSTRAP = "1";
    __CARGO_TESTS_ONLY_SRC_ROOT = "${rustLibSrc}";
    CARGO_TARGET_X86_64_UNKNOWN_UEFI_LINKER = "${lld}/bin/lld-link";
    CARGO_TARGET_X86_64_UNKNOWN_UEFI_RUSTFLAGS = "-C link-arg=/subsystem:efi_boot_service_driver";
  };
  arguments = [
    "--offline"
    "--frozen"
    "--target"
    "x86_64-unknown-uefi"
    "-Zbuild-std=core,alloc,compiler_builtins"
    "-Zbuild-std-features=compiler-builtins-mem"
  ];
}
