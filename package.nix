{
  rustPlatform,
  lib,
  pkg-config,
  pango,
  librsvg,
  gtk4,
  gtk4-layer-shell,
  scaleFactor ? 1.0,
  battery ? true,
}:
rustPlatform.buildRustPackage {
  pname = "dwsh";
  version = "0.0.6";

  src = ./.;
  cargoHash = "sha256-v1C8jdKG5fe2TIXrNeRZVndhKy18KtPSeyIV1Y5g8Ow=";

  nativeBuildInputs = [
    pkg-config
  ];

  env.DWSH_SCALE_FACTOR = toString scaleFactor;

  buildFeatures = lib.optional battery "battery";

  buildInputs = [
    pango
    librsvg
    gtk4
    gtk4-layer-shell
  ];

  meta = {
    description = "A desktop shell for my laptop";
    homepage = "https://codeberg.org/ckgxrg/dwsh";
    license = lib.licenses.bsd2;
    maintainers = with lib.maintainers; [ ckgxrg ];
  };
}
