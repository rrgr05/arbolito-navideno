// Incrusta el icono del arbolito en el .exe (Explorador, escritorio, accesos directos)
fn main() {
    println!("cargo:rerun-if-changed=assets/arbolito.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/arbolito.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=No se pudo incrustar el icono: {e}");
        }
    }
}
