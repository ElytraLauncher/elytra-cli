{
  description = "Elytra CLI - cross-platform command-line Minecraft launcher powered by elytra-core";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (pkgs:
        let
          lib = pkgs.lib;
          # 游戏进程（java + LWJGL/SDL3 natives）dlopen 的系统库；NixOS 上必须经 LD_LIBRARY_PATH 提供
          runtimeLibs = with pkgs; [
            libglvnd
            openal
            vulkan-loader
            xorg.libX11
            xorg.libXcursor
            xorg.libXrandr
            xorg.libXi
            xorg.libXinerama
            xorg.libXext
            xorg.libXfixes
            libxkbcommon
            wayland
            libdecor
            dbus.lib
            systemdLibs
            stdenv.cc.cc.lib
            zlib
            libpulseaudio
            pipewire
            flite
          ];
          elytra-cli = pkgs.rustPlatform.buildRustPackage {
            pname = "elytra-cli";
            version = "0.1.0";
            src = self;
            cargoLock = {
              lockFile = ./Cargo.lock;
              outputHashes = {
                "elytra-domain-0.2.4" = "sha256-3SZCsjcPttVkVzLZrayatbDc9pOHsnlc4uniYs1Sqn8=";
              };
            };
            # nixpkgs 的 cargoSetupHook 默认强制 aws-lc 等链接系统库；这里 opting out，
            # 让 aws-lc-sys/ring/bzip2 像 cargo CI 一样用 vendored 源码构建（仅需 cmake + cc）。
            dontCargoUseSystemLibs = true;
            # libsqlite3-sys（sqlx）未启用 bundled，经 pkg-config 链接系统 sqlite。
            buildInputs = with pkgs; [ sqlite ];
            nativeBuildInputs = with pkgs; [
              cmake
              pkg-config
              rustPlatform.bindgenHook
              makeWrapper
            ];
            doCheck = false;
            postInstall = ''
              wrapProgram $out/bin/elytra-cli \
                --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs} \
                --prefix PATH : ${lib.makeBinPath [ pkgs.jdk25 ]} \
                --set JAVA_HOME ${pkgs.jdk25}
            '';
            meta = {
              description = "Cross-platform command-line Minecraft launcher powered by elytra-core";
              homepage = "https://github.com/ElytraLauncher/elytra-cli";
              license = lib.licenses.gpl3Only;
              mainProgram = "elytra-cli";
              platforms = systems;
            };
          };
        in
        {
          inherit elytra-cli;
          default = elytra-cli;
        });

      overlays.default = final: _prev: {
        elytra-cli = self.packages.${final.system}.default;
      };

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy
            cmake
            pkg-config
            sqlite
            jdk25
          ];
          LIBCLANG_PATH = "${pkgs.libclang.lib}/lib";
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
            libglvnd
            openal
            vulkan-loader
            xorg.libX11
            xorg.libXcursor
            xorg.libXrandr
            xorg.libXi
            xorg.libXinerama
            xorg.libXext
            xorg.libXfixes
            libxkbcommon
            wayland
            libdecor
            dbus.lib
            systemdLibs
            stdenv.cc.cc.lib
            zlib
            libpulseaudio
            pipewire
            flite
          ]);
        };
      });
    };
}