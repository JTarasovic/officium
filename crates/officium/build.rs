fn main() {
    slint_build::compile("ui/app.slint").expect("the Slint UI compiles");

    // The icon Explorer and the taskbar show, from packaging/icons/.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = "../../packaging/icons/officium.ico";
        println!("cargo:rerun-if-changed={icon}");
        winresource::WindowsResource::new()
            .set_icon(icon)
            .compile()
            .expect("the Windows resources compile");
    }
}
