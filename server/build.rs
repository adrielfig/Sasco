fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=../assets/sasco.ico");
    winresource::WindowsResource::new().set_icon("../assets/sasco.ico").compile()
}
