{
  description = "Terminal session manager for AI coding agents";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    crane.url = "github:ipetkov/crane";
  };

  outputs = inputs @ { flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];

      perSystem = { config, self', inputs', pkgs, system, ... }:
        let
          craneLib = inputs.crane.mkLib pkgs;

          # git2 uses vendored-openssl (needs perl to build OpenSSL)
          # and libgit2-sys vendors libgit2 (needs cmake to build it)
          nativeBuildInputs = with pkgs; [
            pkg-config
            perl
            cmake
            installShellFiles
          ];

          buildInputs = with pkgs; [
            zlib # required by vendored libgit2
          ];

          commonArgs = {
            # Cargo source filtering keeps only *.rs, *.toml and Cargo.lock, so
            # every other compile-time embedded asset has to be unioned in
            # explicitly: the acp-worker/adapters manifests that
            # src/acp/adapters.rs reads with include_bytes! (#3204), and
            # assets/session, the identity extension that lets supported agents
            # publish their own conversation id.
            # bundled_sounds holds the built-in sounds src/sound embeds.
            # `scripts/check-nix-embedded-assets.py` fails CI if a new embedded
            # asset lands without being added here.
            src = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [
                (craneLib.fileset.commonCargoSources ./.)
                ./acp-worker/adapters
                ./acp-worker/test-shim/shim.mjs
                ./assets
                ./bundled_sounds
                ./tests/fixtures/acp-events.jsonl
                ./tests/fixtures/app-dirs
                ./tests/fixtures/cli-read
                ./tests/fixtures/fakeAcpAgent.mjs
                ./tests/fixtures/input-line
                ./tests/fixtures/persisted-shapes.json
                ./tests/fixtures/pull-progress
                ./tests/fixtures/pull-stderr
              ];
            };
            strictDeps = true;
            inherit nativeBuildInputs buildInputs;
          };

          # Build only workspace dependencies first (for caching)
          cargoArtifacts = craneLib.buildDepsOnly commonArgs;

          # For the lint and test checks: a release build has no shared test helpers.
          commonArgsDev = commonArgs // { CARGO_PROFILE = "dev"; };
          cargoArtifactsDev = craneLib.buildDepsOnly commonArgsDev;

          aoe = craneLib.buildPackage (commonArgs // {
            inherit cargoArtifacts;
            cargoExtraArgs = "--package agent-of-empires";
            doCheck = false;
            postInstall = ''
              installShellCompletion --cmd aoe \
                --bash <($out/bin/aoe completion bash) \
                --fish <($out/bin/aoe completion fish) \
                --zsh <($out/bin/aoe completion zsh)
            '';

            meta = with pkgs.lib; {
              description = "Terminal session manager for AI coding agents";
              longDescription = ''
                Agent of Empires (AoE) is a terminal session manager for AI coding
                agents on Linux and macOS. Built on tmux, it allows running multiple
                AI agents in parallel across different branches of your codebase,
                each in its own isolated session with optional Docker sandboxing.

                Supports Claude Code, OpenCode, Mistral Vibe, Codex CLI, and Gemini CLI.
              '';
              homepage = "https://github.com/agent-of-empires/agent-of-empires";
              # MIT throughout, plus Apache-2.0 for the herdr-derived state
              # machine in src/tui/hyperlink.rs (see THIRD_PARTY_NOTICES.md).
              license = with licenses; [ mit asl20 ];
              platforms = platforms.unix;
              mainProgram = "aoe";
            };
          });
        in
        {
          packages.default = aoe;

          checks = {
            # Build the packages as checks too
            inherit aoe;

            aoe-clippy = craneLib.cargoClippy (commonArgsDev // {
              cargoArtifacts = cargoArtifactsDev;
              # --all-targets skips e2e (`test = false`); ci.yml lints it.
              cargoClippyExtraArgs = "--package agent-of-empires --package aoe-core --package aoe-daemon-client --all-targets -- --deny warnings";
            });

            aoe-fmt = craneLib.cargoFmt {
              inherit (commonArgs) src;
            };

            aoe-test = craneLib.cargoTest (commonArgsDev // {
              cargoArtifacts = cargoArtifactsDev;
              cargoTestExtraArgs = "--package agent-of-empires --package aoe-core --package aoe-daemon-client";
              nativeBuildInputs = commonArgs.nativeBuildInputs ++ [ pkgs.git pkgs.curl ];
            });
          };

          devShells.default = craneLib.devShell {
            checks = self'.checks;
            packages = with pkgs; [
              rust-analyzer
              tmux
            ];
          };
        };
    };
}
