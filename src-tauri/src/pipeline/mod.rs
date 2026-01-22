use serde::{Deserialize, Serialize};
use serde_json::Value;

pub mod steps;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", content = "params")]
pub enum PipelineStep {
    // 抽出系
    SelectPath {
        path: String,
    },
    FilterItems {
        key: String,
        value: Value,
        op: String,
    },
    KeepKeys {
        keys: Vec<String>,
    },

    // 構造変換系
    RenameKeys {
        mapping: std::collections::HashMap<String, String>,
    },
    Flatten {
        separator: Option<String>,
    },
    Nest {
        key: String,
        path: Vec<String>,
    },

    // 加工系
    ConvertType {
        key: String,
        target_type: String,
    },
    FormatDate {
        key: String,
        format: String,
    },
    CombineValues {
        keys: Vec<String>,
        dest_key: String,
        separator: String,
    },
}

pub fn execute_pipeline(input: Value, steps: Vec<PipelineStep>) -> Result<Value, String> {
    let mut current_data = input;

    for step in steps {
        current_data = match step {
            // 抽出系
            PipelineStep::SelectPath { path } => steps::extract::select_path(current_data, &path)?,
            PipelineStep::FilterItems { key, value, op } => {
                steps::extract::filter_items(current_data, &key, &value, &op)?
            }
            PipelineStep::KeepKeys { keys } => steps::extract::keep_keys(current_data, &keys)?,

            // 構造変換系
            PipelineStep::RenameKeys { mapping } => {
                steps::transform::rename_keys(current_data, &mapping)?
            }
            PipelineStep::Flatten { separator } => {
                steps::transform::flatten(current_data, &separator)?
            }
            PipelineStep::Nest { key, path } => steps::transform::nest(current_data, &key, &path)?,

            // 加工系
            PipelineStep::ConvertType { key, target_type } => {
                steps::modify::convert_type(current_data, &key, &target_type)?
            }
            PipelineStep::FormatDate { key, format } => {
                steps::modify::format_date(current_data, &key, &format)?
            }
            PipelineStep::CombineValues {
                keys,
                dest_key,
                separator,
            } => steps::modify::combine_values(current_data, &keys, &dest_key, &separator)?,
        };
    }

    Ok(current_data)
}
