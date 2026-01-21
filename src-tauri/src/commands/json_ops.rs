use serde_json::Value;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use tauri::command;

#[command]
pub async fn load_json_file(path: String) -> Result<Value, String> {
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let reader = BufReader::new(file);
    let json: Value = serde_json::from_reader(reader).map_err(|e| e.to_string())?;
    Ok(json)
}

#[command]
pub async fn save_json_file(path: String, content: Value) -> Result<(), String> {
    let file = File::create(&path).map_err(|e| e.to_string())?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, &content).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.to_string())?;
    Ok(())
}

#[command]
pub async fn validate_json(content: String) -> Result<bool, String> {
    let _: Value = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    Ok(true)
}
