{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }: let
    pkgs = nixpkgs.legacyPackages.x86_64-linux;
  in {
    devShells.x86_64-linux.default = pkgs.mkShell {
      MPPTX4_PATH = pkgs.lib.makeBinPath (with pkgs; [ libreoffice ffmpeg poppler-utils curl gnutar gzip coreutils ]);
      MPPTX4_LIB = pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc.lib ];
      MPPTX4_FONT = "${pkgs.noto-fonts-cjk-sans}/share/fonts/opentype/noto-cjk/NotoSansCJK-VF.otf.ttc";
      MPPTX4_FONT_SRC = pkgs.noto-fonts-cjk-sans.src;
      MPPTX4_CERT = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
      CMAKE_POLICY_VERSION_MINIMUM = "3.5";
      packages = with pkgs; [
        cargo rustc rustfmt clippy direnv libreoffice ffmpeg poppler-utils
        curl bubblewrap squashfsTools binutils patchelf gnutar gzip coreutils cmake rustPlatform.bindgenHook python3Packages.python-pptx
      ];
    };
  };
}
