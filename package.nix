{
  lib,
  stdenv,
  fetchFromGitHub,
  autoconf,
  automake,
  libtool,
  pkg-config,
  bison,
  libevent,
  ncurses,
  libutempter ? null,
  utf8proc ? null,
}:

stdenv.mkDerivation (finalAttrs: {
  pname = "tmux";
  version = "3.8";

  src = fetchFromGitHub {
    owner = "tmux";
    repo = "tmux";
    tag = "3.8";
    hash = "sha256-pv2wlr3coo+E0pfpb58giJJQn9PGgMFqtVA6nk+9JdE=";
  };

  patches = [ ./cursor-offset.patch ];
  patchFlags = [ "-p0" ];

  strictDeps = true;
  nativeBuildInputs = [
    autoconf
    automake
    libtool
    pkg-config
    bison
  ];

  buildInputs =
    [
      libevent
      ncurses
    ]
    ++ lib.optional (libutempter != null) libutempter
    ++ lib.optional (utf8proc != null) utf8proc;

  preConfigure = ''
    sh autogen.sh
  '';

  configureFlags =
    [
      "--disable-debug"
      "--sysconfdir=/etc"
      "--localstatedir=/var"
    ]
    ++ lib.optional (libutempter != null) "--enable-utempter"
    ++ lib.optional (utf8proc != null) "--enable-utf8proc";

  enableParallelBuilding = true;

  meta = {
    homepage = "https://github.com/tmux/tmux";
    description = "Terminal multiplexer (patched with cursor-offset)";
    license = lib.licenses.bsd3;
    platforms = lib.platforms.unix;
    mainProgram = "tmux";
  };
})
