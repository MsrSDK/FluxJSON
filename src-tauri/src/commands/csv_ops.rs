use csv::{ReaderBuilder, WriterBuilder};
use serde_json::{Map, Value};
use std::fs::File;
use std::io::BufReader;
use tauri::command;

// オプション設定用の構造体
#[derive(serde::Deserialize)]
pub struct CsvImportOptions {
    pub has_headers: bool,
    pub delimiter: u8,
}

#[command]
pub async fn import_csv(path: String, options: Option<CsvImportOptions>) -> Result<Value, String> {
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let reader = BufReader::new(file);

    let opts = options.unwrap_or(CsvImportOptions {
        has_headers: true,
        delimiter: b',',
    });

    let mut csv_reader = ReaderBuilder::new()
        .has_headers(opts.has_headers)
        .delimiter(opts.delimiter)
        .from_reader(reader);

    let mut result = Vec::new();

    // ヘッダーがある場合はオブジェクトの配列として読み込む
    if opts.has_headers {
        let headers = csv_reader.headers().map_err(|e| e.to_string())?.clone();

        for record in csv_reader.records() {
            let record = record.map_err(|e| e.to_string())?;
            let mut obj = Map::new();

            for (i, field) in record.iter().enumerate() {
                let key = headers.get(i).unwrap_or(&format!("col_{}", i)).to_string();
                // 数値かどうかの簡易チェック（本来は型推論ロジックが必要）
                let val = if let Ok(num) = field.parse::<f64>() {
                    Value::from(num)
                } else if field.to_lowercase() == "true" {
                    Value::Bool(true)
                } else if field.to_lowercase() == "false" {
                    Value::Bool(false)
                } else {
                    Value::String(field.to_string())
                };
                obj.insert(key, val);
            }
            result.push(Value::Object(obj));
        }
    } else {
        // ヘッダーがない場合は配列の配列として読み込む
        for record in csv_reader.records() {
            let record = record.map_err(|e| e.to_string())?;
            let row: Vec<Value> = record
                .iter()
                .map(|field| {
                    if let Ok(num) = field.parse::<f64>() {
                        Value::from(num)
                    } else {
                        Value::String(field.to_string())
                    }
                })
                .collect();
            result.push(Value::Array(row));
        }
    }

    Ok(Value::Array(result))
}

#[command]
pub async fn export_to_csv(data: Value, path: String) -> Result<(), String> {
    let array = data.as_array().ok_or("Data must be an array")?;
    if array.is_empty() {
        return Ok(());
    }

    let mut wtr = WriterBuilder::new()
        .from_path(path)
        .map_err(|e| e.to_string())?;

    // 最初の要素からヘッダーを推測
    if let Some(first) = array.first().and_then(|v| v.as_object()) {
        let headers: Vec<&str> = first.keys().map(|k| k.as_str()).collect();
        wtr.write_record(&headers).map_err(|e| e.to_string())?;

        for item in array {
            if let Some(obj) = item.as_object() {
                let row: Vec<String> = headers
                    .iter()
                    .map(|&h| {
                        if let Some(v) = obj.get(h) {
                            match v {
                                Value::String(s) => s.clone(),
                                _ => v.to_string(),
                            }
                        } else {
                            String::new()
                        }
                    })
                    .collect();
                wtr.write_record(&row).map_err(|e| e.to_string())?;
            }
        }
    } else if let Some(_first) = array.first().and_then(|v| v.as_array()) {
        // 配列の配列の場合
        for item in array {
            if let Some(row) = item.as_array() {
                let record: Vec<String> = row
                    .iter()
                    .map(|v| match v {
                        Value::String(s) => s.clone(),
                        _ => v.to_string(),
                    })
                    .collect();
                wtr.write_record(&record).map_err(|e| e.to_string())?;
            }
        }
    } else {
        return Err("Unsupported data structure for CSV export".to_string());
    }

    wtr.flush().map_err(|e| e.to_string())?;
    Ok(())
}
