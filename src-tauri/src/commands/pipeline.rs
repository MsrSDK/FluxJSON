use serde_json::Value;
use tauri::command;
use crate::pipeline::{PipelineStep, execute_pipeline as run_pipeline};

#[command]
pub async fn execute_pipeline(data: Value, steps: Vec<PipelineStep>) -> Result<Value, String> {
    run_pipeline(data, steps)
}
