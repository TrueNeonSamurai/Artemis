fn main() {
    println!("cargo:rerun-if-changed=assets/artemis.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resources = winres::WindowsResource::new();
        resources
            .set_icon("assets/artemis.ico")
            .set("InternalName", "Artemis")
            .set("OriginalFilename", "artemis.exe")
            .set("ProductName", "Artemis");

        resources
            .compile()
            .expect("failed to embed the Artemis Windows icon and version information");
    }
}
