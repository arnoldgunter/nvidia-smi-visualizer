use nvml_wrapper::Nvml;
use serde::Serialize;
use std::time::Duration;
use tauri::{Emitter};

#[derive(Serialize, Clone)]
struct GpuData {
    device: String,
    utilization: u32,
    vram_used_mb: u64,
    vram_total_mb: u64,
    active_proc: Vec<u32>,
}

fn read_gpus(nvml: &Nvml) -> Vec<GpuData> {
    let mut gpus = Vec::new();
    let Ok(device_count) = nvml.device_count() else {
        return gpus;
    };

    for index in 0..device_count {
        if let Ok(device) = nvml.device_by_index(index) {
            let name = device.name().unwrap_or_else(|_| format!("GPU {}", index));
            let utilization = device.utilization_rates().map(|u| u.gpu).unwrap_or(0);
            let (vram_used_mb, vram_total_mb) = match device.memory_info() {
                Ok(mem) => (mem.used / 1024 / 1024, mem.total / 1024 / 1024),
                Err(_) => (0, 0),
            };
            let active_proc = device
                .running_graphics_processes()
                .map(|procs| procs.into_iter().map(|p| p.pid).collect())
                .unwrap_or_default();

            gpus.push(GpuData {
                device: name,
                utilization,
                vram_used_mb,
                vram_total_mb,
                active_proc,
            });
        }
    }
    gpus
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if let Ok(nvml) = Nvml::init() {
                let app_handle = app.handle().clone();

                std::thread::spawn(move || {
                    loop {
                        let gpus = read_gpus(&nvml);
                        let _ = app_handle.emit("gpu-update", gpus);
                        std::thread::sleep(Duration::from_secs(1));
                    }
                });
            } else {
                eprintln!("NVML konnte nicht initialisiert werden.");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
