fn main() {
    // Icône, version et manifeste Windows.
    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-changed=../assets/MicFilter.ico");
    if embed_resource::compile_for("res/micfilter.rc", ["MicFilter"], embed_resource::NONE).manifest_required().is_err() {
        panic!("ressources Windows non compilées");
    }
}
