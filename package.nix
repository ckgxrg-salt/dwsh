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
  version = "0.0.7";

  src = ./.;
  cargoHash = "sha256-WWaWL9630afjKIQ3Mzvsx9McGHRGTOh/LwWWN9BeFck=";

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
