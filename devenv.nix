{ pkgs, config, ... }:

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
    # version = "2026-11-30";
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
    ];
  };

  treefmt = {
    enable = true;
    config = {
      programs = {
        rustfmt = {
          enable = true;
          package = config.languages.rust.toolchain.rustfmt;
        };
        nixfmt.enable = true;
      };
      settings.global.excludes = [
        ".devenv/**"
        ".direnv/**"
        "target/**"
      ];
    };
  };

  git-hooks.hooks = {
    treefmt.enable = true;
    clippy.enable = true;
  };

  scripts = {
    watcher = {
      exec = ''
        watchexec -c -e rs,toml \
          "cargo clippy --all-targets && cargo nextest run"
      '';
      packages = [ pkgs.watchexec ];
      description = "Run clippy and tests on Rust/TOML changes";
    };

    fetch = {
      exec = ''
        day="''${1:?usage: fetch DAY}"
        mkdir -p inputs puzzles
        aoc download -d "$day" -i "inputs/$day" -p "puzzles/$day.md" --overwrite
      '';
      description = "Download input and puzzle for a day";
    };
  };

  enterTest = "cargo nextest run";
}
