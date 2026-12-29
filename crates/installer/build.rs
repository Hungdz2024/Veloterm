fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=installer.rc");
        println!("cargo:rerun-if-changed=installer.manifest");
        embed_resource::compile("installer.rc", embed_resource::NONE);
    }
}
