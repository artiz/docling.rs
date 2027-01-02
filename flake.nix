# Nix flake for docling.rs (#1710).
#
#   nix run github:docling-project/docling.rs -- report.docx
#   nix profile install github:docling-project/docling.rs
#   nix develop                     # cargo, clippy, rustfmt, ONNX Runtime
#
# The package is the `docling-rs` CLI built with `ort-load-dynamic` (#504):
# Nix builds offline, so `ort-sys` cannot download pyke's prebuilt static
# runtime; the binary instead `dlopen`s nixpkgs' `onnxruntime`, whose path the
# wrapper sets as the default `ORT_DYLIB_PATH` (a caller's own value wins).
# The ONNX models are not part of the package — like a release binary's, they
# come from `scripts/install/download_dependencies.sh` or
# `DOCLING_RS_MODELS_DIR` (`docling-rs doctor` says what is found); every
# format but the PDF/image ML pipeline and speech converts without them.
{
  description = "docling.rs: document conversion (PDF, Office, HTML, audio, …) to Markdown / docling JSON";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin" # nixpkgs dropped x86_64-darwin after 26.05
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      # The workspace version, so a release bump needs no edit here.
      version = (lib.importTOML ./Cargo.toml).workspace.package.version;

      package =
        {
          lib,
          stdenv,
          rustPlatform,
          makeWrapper,
          pkg-config,
          aws-lc,
          oniguruma,
          onnxruntime,
        }:
        rustPlatform.buildRustPackage {
          pname = "docling-rs";
          inherit version;

          # Only what the build reads: the regression corpora (`tests/`,
          # `crates/docling/tests/data`, ~420 MB) stay out of the store.
          src = lib.fileset.toSource {
            root = ./.;
            fileset =
              lib.fileset.difference
                (lib.fileset.unions [
                  ./Cargo.toml
                  ./Cargo.lock
                  ./crates
                ])
                (
                  lib.fileset.unions [
                    ./crates/docling/tests/data
                    ./crates/docling-py
                    ./crates/docling-kt
                  ]
                );
          };

          cargoLock.lockFile = ./Cargo.lock;

          cargoBuildFlags = [
            "-p"
            "docling-cli"
          ];
          buildFeatures = [ "ort-load-dynamic" ];

          nativeBuildInputs = [
            makeWrapper
            pkg-config
          ];
          # nixpkgs' Rust builds link these `-sys` crates against the system
          # library instead of the vendored copy: `aws-lc-sys` (rustls'
          # crypto, remote URLs and model downloads) and `onig_sys` (the
          # chunkers' `tokenizers`).
          buildInputs = [
            aws-lc
            oniguruma
          ];

          # The suites convert the corpora left out of `src` and need the
          # models; CI runs them. `checks.<system>.smoke` runs the binary.
          doCheck = false;

          postInstall = ''
            wrapProgram $out/bin/docling-rs \
              --set-default ORT_DYLIB_PATH ${lib.getLib onnxruntime}/lib/libonnxruntime${stdenv.hostPlatform.extensions.sharedLibrary}
          '';

          meta = {
            description = "Rust port of docling: convert PDF, Office, HTML, audio and more to Markdown / docling JSON";
            homepage = "https://github.com/docling-project/docling.rs";
            license = lib.licenses.mit;
            mainProgram = "docling-rs";
            platforms = systems;
          };
        };
    in
    {
      overlays.default = final: _prev: {
        docling-rs = final.callPackage package { };
      };

      packages = forAllSystems (pkgs: rec {
        docling-rs = pkgs.callPackage package { };
        default = docling-rs;
      });

      apps = forAllSystems (pkgs: {
        default = {
          type = "app";
          program = lib.getExe self.packages.${pkgs.stdenv.hostPlatform.system}.docling-rs;
          meta.description = "The docling-rs CLI";
        };
      });

      checks = forAllSystems (
        pkgs:
        let
          pkg = self.packages.${pkgs.stdenv.hostPlatform.system}.docling-rs;
        in
        {
          inherit (self.packages.${pkgs.stdenv.hostPlatform.system}) docling-rs;
          # A model-free conversion, and the wrapped ONNX Runtime path loads.
          smoke = pkgs.runCommand "docling-rs-smoke" { nativeBuildInputs = [ pkg ]; } ''
            export HOME=$TMPDIR
            printf '# Title\n\nSome *text*.\n' > in.md
            docling-rs in.md --to md > out.md
            grep -q '^# Title' out.md
            docling-rs doctor --json > doctor.json || true   # "ok": false without models
            grep -q '${lib.getLib pkgs.onnxruntime}' doctor.json
            touch $out
          '';
        }
      );

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            clippy
            rustfmt
            pkg-config
            onnxruntime
          ];
          # For `--features ort-load-dynamic` builds; a default build links
          # pyke's downloaded runtime and ignores it.
          ORT_DYLIB_PATH = "${lib.getLib pkgs.onnxruntime}/lib/libonnxruntime${pkgs.stdenv.hostPlatform.extensions.sharedLibrary}";
        };
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
