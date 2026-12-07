fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let build_dir = std::path::Path::new(&manifest_dir).join("../build");
    println!("cargo:rustc-link-search=native={}", build_dir.display());
    println!("cargo:rustc-link-lib=dylib=llb");
    println!("cargo:rustc-link-lib=dylib=llb_imagemetaresolver");
    println!("cargo:rustc-link-lib=dylib=llb_llbbuild");
    println!("cargo:rustc-link-lib=dylib=llb_sourceresolver");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", build_dir.display());
}
