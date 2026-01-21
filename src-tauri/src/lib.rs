mod commands;
mod pipeline; // パイプラインモジュールも読み込むが、コマンドは未登録のままにする

use commands::{json_ops, csv_ops, pipeline as pipeline_cmd};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            json_ops::load_json_file,
            json_ops::save_json_file,
            json_ops::validate_json,
            csv_ops::import_csv,
            csv_ops::export_to_csv,
            pipeline_cmd::execute_pipeline
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
