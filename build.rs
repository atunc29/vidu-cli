fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rustc-env=VIDU_CLI_VERSION={}",
        env!("CARGO_PKG_VERSION")
    );
}
