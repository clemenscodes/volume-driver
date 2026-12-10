{ lib }:
let
  inherit (lib.fileset) toSource unions;
  root = ../../../..;
  manifest = root + "/Cargo.toml";
  lock_file = root + "/Cargo.lock";
  crates = root + "/crates";
in
{
  source = toSource {
    inherit root;
    fileset = unions [
      manifest
      lock_file
      crates
    ];
  };
  inherit lock_file;
}
