use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cabi/build");
    if dir.join("libllb_imagemetaresolver.dylib").exists()
        || dir.join("libllb_imagemetaresolver.so").exists()
        || dir.join("libllb_imagemetaresolver.dll.a").exists()
    {
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rustc-link-lib=dylib=llb_imagemetaresolver");
        println!("cargo:rerun-if-changed={}", dir.display());
    }
}
