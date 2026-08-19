fn main() {
    if cfg!(target_os = "windows") {
        println!("cargo:rerun-if-changed=assets/app.ico");

        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/app.ico");
        res.compile().expect("failed to compile Windows resources");
    }
}
