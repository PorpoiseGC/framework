fn main() {
    // `watched` means that tests can look at what is drawn and heard: always on the Mac, and in a program made for tests.
    println!("cargo:rustc-check-cfg=cfg(watched)");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "none" || std::env::var("CARGO_FEATURE_IN_DOLPHIN").is_ok() {
        println!("cargo:rustc-cfg=watched");
    }
    kit_build::fonts("../fonts/Roboto-Regular.ttf", &[("TINY", 17.0), ("SMALL", 24.0), ("BIG", 56.0)]);
    kit_build::shine();
}
