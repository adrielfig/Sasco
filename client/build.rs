fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=../assets/sasco.ico");
    println!("cargo:rerun-if-changed=sasco.manifest");
    println!("cargo:rerun-if-env-changed=SASCO_SERVER");
    winresource::WindowsResource::new()
        .set_icon("../assets/sasco.ico")
        .set_manifest_file("sasco.manifest")
        .compile()
}
