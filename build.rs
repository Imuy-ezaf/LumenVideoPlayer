fn main() {
    if cfg!(target_os = "windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/lumen.ico");
        res.set("ProductName", "Lumen");
        res.set("FileDescription", "Lumen Video Player");
        res.compile().expect("failed to compile Windows icon resource");
    }
}
