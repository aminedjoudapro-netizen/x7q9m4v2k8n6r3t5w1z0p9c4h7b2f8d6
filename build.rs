fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "account",
        "performance_sample",
        "dns_repair",
        "scan",
        "history",
        "recovery_status",
        "repair_history",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("build application manifest");
}
