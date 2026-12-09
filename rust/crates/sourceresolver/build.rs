use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cabi/build");
    if dir.join("libllb_sourceresolver.dylib").exists()
        || dir.join("libllb_sourceresolver.so").exists()
        || dir.join("libllb_sourceresolver.dll.a").exists()
    {
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rustc-link-lib=dylib=llb_sourceresolver");
        println!("cargo:rerun-if-changed={}", dir.display());
    }
}
