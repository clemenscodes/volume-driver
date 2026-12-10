{ callPackage }:
let
  workspace = callPackage ./workspace { };
  firmware_compilation = callPackage ./firmware_compilation {
    inherit workspace;
  };
  driver = callPackage ./driver { inherit firmware_compilation workspace; };
in
{
  inherit driver;
  default = driver;
}
