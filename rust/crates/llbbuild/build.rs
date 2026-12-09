use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cabi/build");
    if dir.join("libllb_llbbuild.dylib").exists()
        || dir.join("libllb_llbbuild.so").exists()
        || dir.join("libllb_llbbuild.dll.a").exists()
    {
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rustc-link-lib=dylib=llb_llbbuild");
        println!("cargo:rerun-if-changed={}", dir.display());
    }
}
