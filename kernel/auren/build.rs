fn main() {
    println!("cargo:rerun-if-changed=x86_64.ld");
    if std::env::var("TARGET").as_deref() == Ok("x86_64-unknown-none") {
        let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        if std::env::var_os("CARGO_FEATURE_SYSTEM").is_some() {
            let runtime = format!("{root}/../../myos/build/runtime.o");
            println!("cargo:rerun-if-changed={runtime}");
            println!("cargo:rustc-link-arg-bin=auren={runtime}");
        }
        println!("cargo:rustc-link-arg-bin=auren=-T{root}/x86_64.ld");
        println!("cargo:rustc-link-arg-bin=auren=-static");
        println!("cargo:rustc-link-arg-bin=auren=--no-pie");
    }
}
