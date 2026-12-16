# Nix shell for building tmux with cursor-offset.patch applied.
{ pkgs ? import <nixpkgs> { } }:

pkgs.mkShell {
  name = "tmux-dev";

  nativeBuildInputs = with pkgs; [
    autoconf
    automake
    libtool
    pkg-config
    bison
    gnumake
  ];

  buildInputs = with pkgs; [
    libevent
    ncurses
    utf8proc
    libutempter
  ];

  shellHook = ''
    echo "tmux dev shell: run 'sh autogen.sh && ./configure --disable-debug && make -j$(nproc)'"
  '';
}
