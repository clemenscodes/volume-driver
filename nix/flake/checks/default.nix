{
  callPackage,
  driver,
}:
let
  workspace = callPackage ../packages/workspace { };
  firmware_compilation = callPackage ../packages/firmware_compilation {
    inherit workspace;
  };
  rust = callPackage ./rust { inherit workspace; };
in
{
  inherit rust;
  clippy = callPackage ./clippy { inherit firmware_compilation rust; };
  rustfmt = callPackage ./rustfmt { inherit workspace; };
  end_to_end = callPackage ./end_to_end { inherit driver; };
}
