fn main() {
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../assets/img/firemark.ico");
        resource.compile().expect("failed to embed the Windows executable icon");
    }
}
