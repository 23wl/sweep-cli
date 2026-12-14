fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=installer/sweep.ico");
        winresource::WindowsResource::new()
            .set_icon("installer/sweep.ico")
            .compile()
            .expect("embed Sweep icon");
    }
}
