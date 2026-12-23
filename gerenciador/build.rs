fn main() {
    println!("cargo:rerun-if-changed=assets/icone.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/icone.ico")
        .set_language(0x0416) // português do Brasil
        .set("ProductName", "Gerenciador do ChatGPT")
        .set("FileDescription", "Gerenciador do ChatGPT")
        .set("CompanyName", "Raul Kiaer")
        .set("LegalCopyright", "Raul Kiaer")
        .compile()
        .expect("recursos do Windows");
}
