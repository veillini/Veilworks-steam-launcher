fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/veilworks-cat.ico");
        res.set("FileDescription", "Veilworks Steam");
        res.set("ProductName", "Veilworks Steam");
        res.compile().expect("Nie udalo sie osadzic ikony Windows");
    }
}
