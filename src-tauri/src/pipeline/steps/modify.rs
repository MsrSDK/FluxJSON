use chrono::{DateTime, NaiveDateTime, Utc};
use serde_json::Value;

pub fn convert_type(data: Value, key: &str, target_type: &str) -> Result<Value, String> {
    match data {
        Value::Object(mut map) => {
            if let Some(val) = map.remove(key) {
                let new_val = match target_type {
                    "string" => Value::String(match &val {
                        Value::String(s) => s.clone(),
                        _ => val.to_string(),
                    }),
                    "number" => {
                        let s = match &val {
                            Value::String(s) => s.clone(),
                            _ => val.to_string(),
                        };
                        if let Ok(n) = s.parse::<f64>() {
                            Value::from(n)
                        } else {
                            val // 変換失敗時は元に戻す
                        }
                    }
                    "boolean" => {
                        let s = val.to_string().to_lowercase();
                        if s == "true" || s == "1" || s == "\"true\"" {
                            Value::Bool(true)
                        } else if s == "false" || s == "0" || s == "\"false\"" {
                            Value::Bool(false)
                        } else {
                            val
                        }
                    }
                    _ => val,
                };
                map.insert(key.to_string(), new_val);
            }
            Ok(Value::Object(map))
        }
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr
                .into_iter()
                .map(|item| convert_type(item, key, target_type))
                .collect();
            Ok(Value::Array(new_arr?))
        }
        _ => Ok(data),
    }
}

pub fn format_date(data: Value, key: &str, format: &str) -> Result<Value, String> {
    match data {
        Value::Object(mut map) => {
            if let Some(val) = map.remove(key) {
                let new_val = if let Some(s) = val.as_str() {
                    // 様々な日付形式のパースを試みる
                    let date = DateTime::parse_from_rfc3339(s)
                        .map(|dt| dt.with_timezone(&Utc))
                        .or_else(|_| {
                            NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
                                .map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc))
                        })
                        .ok();

                    if let Some(dt) = date {
                        Value::String(dt.format(format).to_string())
                    } else {
                        val
                    }
                } else {
                    val
                };
                map.insert(key.to_string(), new_val);
            }
            Ok(Value::Object(map))
        }
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr
                .into_iter()
                .map(|item| format_date(item, key, format))
                .collect();
            Ok(Value::Array(new_arr?))
        }
        _ => Ok(data),
    }
}

pub fn combine_values(
    data: Value,
    keys: &[String],
    dest_key: &str,
    separator: &str,
) -> Result<Value, String> {
    match data {
        Value::Object(mut map) => {
            let mut parts = Vec::new();
            for key in keys {
                if let Some(val) = map.get(key) {
                    parts.push(match val {
                        Value::String(s) => s.clone(),
                        _ => val.to_string(),
                    });
                }
            }

            if !parts.is_empty() {
                let combined = parts.join(separator);
                map.insert(dest_key.to_string(), Value::String(combined));
            }
            Ok(Value::Object(map))
        }
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr
                .into_iter()
                .map(|item| combine_values(item, keys, dest_key, separator))
                .collect();
            Ok(Value::Array(new_arr?))
        }
        _ => Ok(data),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_convert_type() {
        let data = json!({
            "num_str": "123",
            "bool_str": "true",
            "num": 456,
            "bool": false
        });

        // String to Number
        let res = convert_type(data.clone(), "num_str", "number").unwrap();
        assert_eq!(res.get("num_str").unwrap(), &json!(123.0));

        // String to Boolean
        let res = convert_type(data.clone(), "bool_str", "boolean").unwrap();
        assert_eq!(res.get("bool_str").unwrap(), &json!(true));

        // Number to String
        let res = convert_type(data.clone(), "num", "string").unwrap();
        assert_eq!(res.get("num").unwrap(), &json!("456"));
    }

    #[test]
    fn test_format_date() {
        let data = json!({
            "ts_iso": "2023-01-01T15:00:00+09:00",
            "ts_sql": "2023-01-01 15:00:00"
        });

        // ISO8601 -> Custom
        let res = format_date(data.clone(), "ts_iso", "%Y/%m/%d").unwrap();
        assert_eq!(res.get("ts_iso").unwrap(), &json!("2023/01/01"));

        // SQL format -> Custom
        let res = format_date(data.clone(), "ts_sql", "%H:%M").unwrap();
        assert_eq!(res.get("ts_sql").unwrap(), &json!("15:00"));
    }

    #[test]
    fn test_combine_values() {
        let data = json!({
            "first": "John",
            "last": "Doe"
        });

        let res = combine_values(
            data,
            &vec!["first".to_string(), "last".to_string()],
            "full_name",
            " ",
        )
        .unwrap();
        assert_eq!(res.get("full_name").unwrap(), &json!("John Doe"));
    }
}
