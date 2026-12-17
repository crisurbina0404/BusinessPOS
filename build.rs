use std::path::PathBuf;
use std::process::Command;

fn main() {
    slint_build::compile("ui/app.slint").unwrap();

    // Icono del ejecutable (Explorador, barra de tareas e instalador).
    let resource = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("businesspos-icon.o");
    let status = Command::new("windres")
        .args(["--input", "assets/businesspos.rc", "--output"])
        .arg(&resource)
        .args(["--include-dir", "assets"])
        .status()
        .expect("no se encontró windres: agrega MinGW-w64 al PATH");
    assert!(
        status.success(),
        "windres no pudo compilar assets/businesspos.rc"
    );
    println!("cargo:rustc-link-arg={}", resource.display());
    println!("cargo:rerun-if-changed=assets/businesspos.rc");
    println!("cargo:rerun-if-changed=assets/businesspos.ico");
}
