fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "account",
        "optimization_snapshot",
        "performance_sample",
        "dns_repair",
        "service_repair",
        "cleanup_staging",
        "scan",
        "history",
        "recovery_status",
        "repair_history",
        "monitoring",
        "trial",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("build application manifest");
}
