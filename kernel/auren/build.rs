fn main() {
    println!("cargo:rerun-if-changed=x86_64.ld");
    if std::env::var("TARGET").as_deref() == Ok("x86_64-unknown-none") {
        let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-arg-bin=auren=-T{root}/x86_64.ld");
        println!("cargo:rustc-link-arg-bin=auren=-static");
        println!("cargo:rustc-link-arg-bin=auren=--no-pie");
    }
}
