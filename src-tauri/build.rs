fn main() {
    println!("cargo:rerun-if-env-changed=SHABGARD_UPDATE_CERT_SHA256");
    tauri_build::build()
}
