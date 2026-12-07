fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=../../assets/resource.rc");
        println!("cargo:rerun-if-changed=../../assets/resource_gnu.rc");
        println!("cargo:rerun-if-changed=../../assets/meomeo.ico");
        println!("cargo:rerun-if-changed=../../assets/app.manifest");
        let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
        let rc = if target_env == "gnu" {
            "../../assets/resource_gnu.rc"
        } else {
            "../../assets/resource.rc"
        };
        let _ = embed_resource::compile(rc, embed_resource::NONE);
    }
}
