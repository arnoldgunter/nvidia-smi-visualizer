// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use nvml_wrapper::{Nvml, error::NvmlError};
use rand::RngExt;
use serde::Serialize;

#[tauri::command]
fn random_number() -> u32 {
    let mut rng = rand::rng();
    rng.random_range(0..10)
}

#[derive(Serialize)]
struct GpuData {
    device: String,
    utilization: u32,
    vram_used_mb: u64,
    vram_total_mb: u64,
    active_proc: Vec<u32>, // Prozess-IDs (PIDs) der laufenden Grafikprozesse
}

#[tauri::command]
fn get_gpu_data() -> Result<Vec<GpuData>, String> {
    let nvml = Nvml::init().map_err(|e| format!("NVML Fehler: {}", e))?;

    let device_count = nvml.device_count().map_err(|e| e.to_string())?;
    let mut gpus = Vec::new();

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
                utilization: utilization,
                vram_used_mb: vram_used_mb,
                vram_total_mb: vram_total_mb,
                active_proc: active_proc,
            });
        }
    }
    Ok(gpus)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_gpu_data])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
