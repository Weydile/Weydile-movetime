fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=MoveTime.ico");
        winresource::WindowsResource::new()
            .set_icon("MoveTime.ico")
            .set("ProductName", "MoveTime")
            .set("FileDescription", "MoveTime")
            .compile()
            .unwrap();
    }
}
