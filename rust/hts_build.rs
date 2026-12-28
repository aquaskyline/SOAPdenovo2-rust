use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_LIBDIR");
    let output = Command::new("pkg-config")
        .args(["--libs", "htslib"])
        .output()
        .expect("pkg-config is required to discover HTSlib");
    assert!(output.status.success(), "HTSlib was not found by pkg-config");
    let flags = String::from_utf8(output.stdout).expect("non-UTF-8 pkg-config output");
    for flag in flags.split_whitespace() {
        if let Some(path) = flag.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={path}");
        } else if let Some(library) = flag.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={library}");
        } else if flag.starts_with("-Wl,") {
            println!("cargo:rustc-link-arg={flag}");
        }
    }
    println!("cargo:rustc-link-lib=z");
}
