fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_manifest_file("vcache-controller.manifest");
        res.compile().unwrap();
    }
}
