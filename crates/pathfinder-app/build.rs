fn main() {
    println!("cargo:rerun-if-changed=../../build/icon.ico");

    #[cfg(target_os = "windows")]
    {
        let ico = std::path::Path::new("../../build/icon.ico");
        if ico.exists()
            && let Some(ico_str) = ico.to_str()
        {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico_str);
            res.set("ProductName", "Pathfinder");
            res.set("FileDescription", "Pathfinder Git Client");
            if let Err(err) = res.compile() {
                println!("cargo:warning=Could not embed Windows icon resource: {err}");
            }
        }
    }
}
