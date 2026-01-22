use serde_json::Value;

// ヘルパー: パスに基づいて値を取得する（参照を返すライフタイムの問題があるため、Cloneして返すか、慎重に実装）
// ここでは簡略化のため、select_pathのロジックを再利用するが、参照は返せないのでCloneする
fn get_value_by_path(data: &Value, path: &str) -> Option<Value> {
    if path.is_empty() || path == "$" {
        return Some(data.clone());
    }

    let parts: Vec<&str> = path.split('.').collect();
    let mut current = data;

    for part in parts {
        if part.is_empty() {
            continue;
        }

        match current {
            Value::Object(map) => {
                if let Some(val) = map.get(part) {
                    current = val;
                } else {
                    return None;
                }
            }
            Value::Array(arr) => {
                if let Ok(idx) = part.parse::<usize>() {
                    if let Some(val) = arr.get(idx) {
                        current = val;
                    } else {
                        return None;
                    }
                } else {
                    return None;
                }
            }
            _ => return None,
        }
    }

    Some(current.clone())
}

pub fn select_path(data: Value, path: &str) -> Result<Value, String> {
    get_value_by_path(&data, path).ok_or_else(|| format!("Path not found: {}", path))
}

pub fn filter_items(data: Value, key: &str, target: &Value, op: &str) -> Result<Value, String> {
    match data {
        Value::Array(arr) => {
            let filtered: Vec<Value> = arr
                .into_iter()
                .filter(|item| {
                    // keyがパス形式（e.g. "address.city"）の場合に対応
                    if let Some(val) = get_value_by_path(item, key) {
                        match op {
                            "eq" => &val == target,
                            "neq" => &val != target,
                            "gt" => {
                                // 数値比較を試みる
                                if let (Some(v), Some(t)) = (val.as_f64(), target.as_f64()) {
                                    v > t
                                } else {
                                    false // 型不一致などはfalse
                                }
                            }
                            "lt" => {
                                if let (Some(v), Some(t)) = (val.as_f64(), target.as_f64()) {
                                    v < t
                                } else {
                                    false
                                }
                            }
                            "contains" => {
                                if let Some(s) = val.as_str() {
                                    if let Some(target_str) = target.as_str() {
                                        return s.contains(target_str);
                                    }
                                }
                                false
                            }
                            _ => true,
                        }
                    } else {
                        false
                    }
                })
                .collect();
            Ok(Value::Array(filtered))
        }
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
        }
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> =
                arr.into_iter().map(|item| keep_keys(item, keys)).collect();
            Ok(Value::Array(new_arr?))
        }
        _ => Ok(data), // プリミティブはそのまま
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_select_path() {
        let data = json!({
            "users": [
                { "name": "Alice", "age": 30 },
                { "name": "Bob", "age": 25 }
            ],
            "meta": {
                "page": 1,
                "total": 100
            }
        });

        // Root
        assert_eq!(select_path(data.clone(), "$").unwrap(), data);
        assert_eq!(select_path(data.clone(), "").unwrap(), data);

        // Simple key
        assert_eq!(
            select_path(data.clone(), "meta").unwrap(),
            json!({ "page": 1, "total": 100 })
        );

        // Nested key
        assert_eq!(select_path(data.clone(), "meta.page").unwrap(), json!(1));

        // Array index
        assert_eq!(
            select_path(data.clone(), "users.0").unwrap(),
            json!({ "name": "Alice", "age": 30 })
        );
        assert_eq!(
            select_path(data.clone(), "users.1.name").unwrap(),
            json!("Bob")
        );

        // Error cases
        assert!(select_path(data.clone(), "meta.invalid").is_err());
        assert!(select_path(data.clone(), "users.10").is_err());
    }

    #[test]
    fn test_filter_items() {
        let data = json!([
            { "name": "Alice", "age": 30, "active": true, "address": { "city": "Tokyo" } },
            { "name": "Bob", "age": 25, "active": false, "address": { "city": "Osaka" } },
            { "name": "Charlie", "age": 35, "active": true, "address": { "city": "Tokyo" } }
        ]);

        // Eq
        let res = filter_items(data.clone(), "active", &json!(true), "eq").unwrap();
        assert_eq!(res.as_array().unwrap().len(), 2);

        // Nested key
        let res = filter_items(data.clone(), "address.city", &json!("Tokyo"), "eq").unwrap();
        assert_eq!(res.as_array().unwrap().len(), 2);

        let res = filter_items(data.clone(), "address.city", &json!("Osaka"), "eq").unwrap();
        assert_eq!(res.as_array().unwrap().len(), 1);

        // Gt
        let res = filter_items(data.clone(), "age", &json!(30), "gt").unwrap();
        assert_eq!(res.as_array().unwrap().len(), 1); // Charlie (35) only

        // Lt
        let res = filter_items(data.clone(), "age", &json!(30), "lt").unwrap();
        assert_eq!(res.as_array().unwrap().len(), 1); // Bob (25) only

        // Contains
        let res = filter_items(data.clone(), "name", &json!("li"), "contains").unwrap();
        assert_eq!(res.as_array().unwrap().len(), 2); // Alice, Charlie
    }

    #[test]
    fn test_keep_keys() {
        let data = json!([
            { "name": "Alice", "age": 30, "meta": "x" },
            { "name": "Bob", "age": 25, "meta": "y" }
        ]);

        let res = keep_keys(data, &vec!["name".to_string()]).unwrap();
        let arr = res.as_array().unwrap();

        assert_eq!(arr[0], json!({ "name": "Alice" }));
        assert_eq!(arr[1], json!({ "name": "Bob" }));
    }
}
