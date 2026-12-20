{
  pkgs ? import <nixpkgs> {},
}:
let
  org = builtins.fetchTarball {
    name = "org-9.8.13";
    url = "https://elpa.gnu.org/packages/org-9.8.13.tar";
    sha256 = "sha256-JLsM2TPMtKsvifqZ+emB/rSohF899cNXt4wpj+7O06E=";
  };

  org-emacs = pkgs.writeShellScriptBin "org-emacs" ''
    unset EMACSLOADPATH EMACSNATIVELOADPATH
    exec ${pkgs.emacs-nox}/bin/emacs -Q --batch -L ${org} \
      -l org -l org-element -l org-inlinetask "$@"
  '';
in
pkgs.mkShell {
  packages = with pkgs; [
    rustc
    cargo
    rustfmt
    clippy
    lld
    wasm-bindgen-cli
    nodejs
    esbuild
    emacs-nox
    org-emacs
  ];
}
