{
  lib,
  stdenv,
  rustPlatform,
  cargo-tauri,
  importNpmLock,
  nodejs,
  rcodesign,
  gitMinimal,
  gh,
  pkg-config,
  dbus,
  gtk3,
  webkitgtk_4_1,
  wrapGAppsHook3,
  xdg-utils,
}:
let
  inherit (stdenv.hostPlatform) isDarwin isLinux;
  tools = lib.makeBinPath (
    [
      gitMinimal
      gh
    ]
    ++ lib.optional isLinux xdg-utils
  );
in
rustPlatform.buildRustPackage {
  pname = "reviewer";
  src = ./.;
  inherit (lib.importJSON ./package.json) version;

  cargoLock.lockFile = ./Cargo.lock;
  npmDeps = importNpmLock { npmRoot = ./.; };
  nativeBuildInputs = [
    cargo-tauri.hook
    nodejs
    importNpmLock.npmConfigHook
  ]
  ++ lib.optionals isLinux [
    pkg-config
    wrapGAppsHook3
  ]
  ++ lib.optional isDarwin rcodesign;
  buildInputs = lib.optionals isLinux [
    dbus
    gtk3
    webkitgtk_4_1
  ];
  nativeCheckInputs = [ gitMinimal ];
  # The GitHub transport tests serve fixture responses on loopback.
  __darwinAllowLocalNetworking = isDarwin;

  postPatch = lib.optionalString isDarwin ''
    # The login shell's PATH otherwise takes precedence over a wrapper.
    substituteInPlace src-tauri/src/shell_path.rs \
      --replace-fail 'shell.as_deref(),' 'Some("${tools}"), shell.as_deref(),'
    substituteInPlace src/components/updates/store.ts src/components/settings/AboutSection.tsx \
      --replace-fail 'usePreference(CHECK_FOR_UPDATES, true)' 'usePreference(CHECK_FOR_UPDATES, false)'
  '';
  preFixup = lib.optionalString isLinux ''
    prependToVar gappsWrapperArgs --prefix PATH : "${tools}"
  '';
  postInstall = lib.optionalString isDarwin ''
    mkdir -p "$out/bin"
    ln -s "$out/Applications/Reviewer.app/Contents/MacOS/reviewer" "$out/bin/reviewer"
  '';
  postFixup = lib.optionalString isDarwin ''
    rcodesign sign "$out/Applications/Reviewer.app"
  '';

  meta = {
    description = "Offline GitHub pull request reviews";
    homepage = "https://reviewer.elph.dev/";
    license = lib.licenses.mit;
    mainProgram = "reviewer";
    platforms = [
      "aarch64-darwin"
      "aarch64-linux"
      "x86_64-linux"
    ];
  };
}
