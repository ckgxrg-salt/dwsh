{
  rustPlatform,
  lib,
  pkg-config,
  pango,
  librsvg,
  gtk4,
  gtk4-layer-shell,
  aws-lc,
  scaleFactor ? 1.0,
  battery ? true,
}:
rustPlatform.buildRustPackage {
  pname = "dwsh";
  version = "0.0.5";

  src = ./.;
  cargoHash = "sha256-0q+fH4UzkydnV4V+G8IP4HerZ2WpiobfEjdeL8WJt5o=";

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
    aws-lc
  ];

  meta = {
    description = "A desktop shell for my laptop";
    homepage = "https://codeberg.org/ckgxrg/dwsh";
    license = lib.licenses.bsd2;
    maintainers = with lib.maintainers; [ ckgxrg ];
  };
}
