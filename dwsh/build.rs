use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-env-changed=DWSH_SCALE_FACTOR");
    let scale = env::var("DWSH_SCALE_FACTOR")
        .unwrap_or_else(|_| "1.0".into())
        .parse::<f32>()
        .expect("DWSH_SCALE_FACTOR must be a number");
    assert!(
        scale.is_finite() && scale > 0.0,
        "DWSH_SCALE_FACTOR must be finite and positive"
    );

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("scale_factor.rs"), format!("{scale:?}")).unwrap();
}
