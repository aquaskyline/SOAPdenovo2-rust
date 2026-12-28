fn main() {
    println!("cargo:rustc-link-search=native=/opt/homebrew/opt/htslib/lib");
    println!("cargo:rustc-link-lib=hts");
    println!("cargo:rustc-link-lib=z");
}
