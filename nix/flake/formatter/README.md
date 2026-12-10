# Formatter

The formatter of the flake, which `nix fmt` runs: nixfmt, the official formatter of Nix, through
treefmt, with a width of 80 characters, for every Nix file outside a directory `foreign_code`.
