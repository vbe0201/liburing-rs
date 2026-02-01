{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = {
    flake-utils,
    rust-overlay,
    ...
  } @ inputs:
    flake-utils.lib.eachDefaultSystem (
      system: let
        overlays = [(import rust-overlay)];
        pkgs = import inputs.nixpkgs {
          inherit system overlays;
        };
      in {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            gnumake
            rust-bindgen
            llvmPackages.libllvm
            llvmPackages.llvm
            llvmPackages.llvm.dev
            llvmPackages.libclang.dev
            (rust-bin.stable.latest.default.override {
              extensions = ["rust-src" "rust-analyzer"];
            })
          ];

          shellHook = ''
            export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"
            export LIBRARY_PATH="${pkgs.llvmPackages.compiler-rt-libc}/lib/linux:$LIBRARY_PATH"
            export LD_LIBRARY_PATH="${pkgs.llvmPackages.compiler-rt-libc}/lib/linux:$LD_LIBRARY_PATH"
            export BINDGEN_EXTRA_CLANG_ARGS="$(
                  < ${pkgs.llvmPackages.stdenv.cc}/nix-support/libc-crt1-cflags
                ) $(
                  < ${pkgs.llvmPackages.stdenv.cc}/nix-support/libc-cflags
                ) $(
                  < ${pkgs.llvmPackages.stdenv.cc}/nix-support/cc-cflags
                ) $(
                  < ${pkgs.llvmPackages.stdenv.cc}/nix-support/libcxx-cxxflags
                ) \
                -isystem ${pkgs.glibc.dev}/include \
                -idirafter ${pkgs.llvmPackages.clang}/lib/clang/${pkgs.lib.getVersion pkgs.llvmPackages.clang}/include"
          '';
        };
      }
    );
}
