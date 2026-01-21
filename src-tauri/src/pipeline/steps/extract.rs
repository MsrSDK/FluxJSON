use serde_json::{Value, json};

pub fn select_path(data: Value, path: &str) -> Result<Value, String> {
    if path.is_empty() || path == "$" {
        return Ok(data);
    }

    let parts: Vec<&str> = path.split('.').collect();
    let mut current = &data;

    for part in parts {
        if part.is_empty() { continue; }
        
        match current {
            Value::Object(map) => {
                if let Some(val) = map.get(part) {
                    current = val;
                } else {
                    return Err(format!("Path not found: {}", part));
                }
            },
            Value::Array(arr) => {
                // 配列のインデックスアクセス対応 (e.g., "users.0.name")
                if let Ok(idx) = part.parse::<usize>() {
                    if let Some(val) = arr.get(idx) {
                        current = val;
                    } else {
                        return Err(format!("Index out of bounds: {}", idx));
                    }
                } else {
                    return Err(format!("Cannot access property '{}' on array", part));
                }
            },
            _ => return Err(format!("Cannot access property '{}' on primitive value", part)),
        }
    }

    Ok(current.clone())
}

pub fn filter_items(data: Value, key: &str, target: &Value, op: &str) -> Result<Value, String> {
    match data {
        Value::Array(arr) => {
            let filtered: Vec<Value> = arr.into_iter().filter(|item| {
                if let Some(val) = item.get(key) {
                    match op {
                        "eq" => val == target,
                        "neq" => val != target,
                        "contains" => {
                            if let Some(s) = val.as_str() {
                                if let Some(target_str) = target.as_str() {
                                    return s.contains(target_str);
                                }
                            }
                            false
                        },
                        _ => true, // 未知の演算子はパス
                    }
                } else {
                    false
                }
            }).collect();
            Ok(Value::Array(filtered))
        },
        _ => Err("Filter can only be applied to arrays".to_string()),
    }
}

pub fn keep_keys(data: Value, keys: &[String]) -> Result<Value, String> {
    match data {
        Value::Object(map) => {
            let mut new_map = serde_json::Map::new();
            for key in keys {
                if let Some(val) = map.get(key) {
                    new_map.insert(key.clone(), val.clone());
                }
            }
            Ok(Value::Object(new_map))
        },
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr.into_iter().map(|item| keep_keys(item, keys)).collect();
            Ok(Value::Array(new_arr?))
        },
        _ => Ok(data), // プリミティブはそのまま
    }
}
