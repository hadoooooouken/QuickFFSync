fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=qff.ico");
    println!("cargo:rerun-if-changed=assets/QuickFFSync.manifest");

    #[cfg(windows)]
    {
        // FileVersion / ProductVersion come from `package.version`.
        let mut res = winresource::WindowsResource::new();
        res.set_icon("qff.ico")
            .set_manifest_file("assets/QuickFFSync.manifest")
            .set("ProductName", "QuickFFSync")
            .set("FileDescription", "QuickFFSync")
            .set("LegalCopyright", "Copyright (C) 2026 hadouken")
            .set("OriginalFilename", "QuickFFSync.exe")
            .set("InternalName", "QuickFFSync");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to compile Windows resource: {e}");
        }
    }
}
