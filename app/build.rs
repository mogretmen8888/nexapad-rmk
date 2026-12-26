// exe'ye ikon ve surum bilgisi gomer. Basarisiz olursa (rc.exe yoksa) derlemeyi DURDURMAZ, sadece uyarir.
fn main() {
    println!("cargo:rerun-if-changed=assets/nexapad.ico");
    // Windows disinda capraz derleme: ikonu windres ile gom
    #[cfg(not(windows))]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out = std::env::var("OUT_DIR").unwrap();
        let (rc, obj) = (format!("{out}/app.rc"), format!("{out}/app_res.o"));
        std::fs::write(&rc, "1 ICON \"assets/nexapad.ico\"\n").unwrap();
        let ok = std::process::Command::new("x86_64-w64-mingw32-windres")
            .args(["-I", ".", &rc, &obj])
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "windres basarisiz");
        println!("cargo:rustc-link-arg-bins={obj}");
    }
    #[cfg(windows)]
    {
        let r = std::panic::catch_unwind(|| {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/nexapad.ico");
            res.set("ProductName", "Nexapad RMK");
            res.set("FileDescription", "Nexapad RMK");
            res.compile()
        });
        match r {
            Ok(Ok(())) => {}
            Ok(Err(e)) => println!("cargo:warning=exe ikonu gomulemedi: {e}"),
            Err(_) => println!("cargo:warning=exe ikonu gomulemedi (rc.exe bulunamadi?)"),
        }
    }
}
