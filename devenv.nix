{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  packages = with pkgs; [
    git
    aoc-cli

    # namtao defaults
    bacon
    cargo-seek # find packages
    cargo-nextest # better tests
  ];

  languages.rust = {
    enable = true;
    channel = "nightly";
    components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" ];
  };
  treefmt = {
    enable = true;
    config.programs.rustfmt.enable = true;
  };

  scripts.watcher = {
    exec = ''
      watchexec -c -e rs \
      "cargo clippy && cargo nextest run"
    '';
    packages = [ pkgs.watchexec ];
    description = "Rebuilds and runs app with supressed warnings";
  };

  git-hooks.hooks = {
    rustfmt.enable = true;
    clippy.enable = true;
  };

  enterShell = ''
    echo "Crates ready to update with 'cargo update'";
    cargo update -n
    echo "---"
    aoc calendar
  '';
}
