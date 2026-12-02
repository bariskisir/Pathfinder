fn main() {
    println!("cargo:rerun-if-changed=../../build/icon.ico");

    #[cfg(target_os = "windows")]
    {
        let ico = std::path::Path::new("../../build/icon.ico");
        if ico.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico.to_str().expect("valid UTF-8 icon path"));
            res.set("ProductName", "Pathfinder");
            res.set("FileDescription", "Pathfinder Git Client");
            if let Err(err) = res.compile() {
                println!("cargo:warning=Could not embed Windows icon resource: {err}");
            }
        }
    }
}
