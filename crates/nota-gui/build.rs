//! Embeds the application icon in the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=windows/nota.rc");
    println!("cargo:rerun-if-changed=../../assets/icons/nota.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("windows/nota.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("the icon resource compiles");
    }
}
