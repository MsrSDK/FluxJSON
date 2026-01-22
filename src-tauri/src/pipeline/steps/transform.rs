use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub fn rename_keys(data: Value, mapping: &HashMap<String, String>) -> Result<Value, String> {
    match data {
        Value::Object(map) => {
            let mut new_map = Map::new();
            for (key, val) in map {
                let new_key = mapping.get(&key).cloned().unwrap_or(key);
                new_map.insert(new_key, val);
            }
            Ok(Value::Object(new_map))
        }
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr
                .into_iter()
                .map(|item| rename_keys(item, mapping))
                .collect();
            Ok(Value::Array(new_arr?))
        }
        _ => Ok(data),
    }
}

pub fn flatten(data: Value, separator: &Option<String>) -> Result<Value, String> {
    let sep = separator.as_deref().unwrap_or(".");

    match data {
        Value::Object(map) => {
            let mut new_map = Map::new();
            flatten_object(&map, &mut new_map, "", sep);
            Ok(Value::Object(new_map))
        }
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr
                .into_iter()
                .map(|item| flatten(item, separator))
                .collect();
            Ok(Value::Array(new_arr?))
        }
        _ => Ok(data),
    }
}

fn flatten_object(
    old_map: &Map<String, Value>,
    new_map: &mut Map<String, Value>,
    prefix: &str,
    sep: &str,
) {
    for (key, value) in old_map {
        let new_key = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{}{}{}", prefix, sep, key)
        };

        match value {
            Value::Object(inner_map) => {
                flatten_object(inner_map, new_map, &new_key, sep);
            }
            _ => {
                new_map.insert(new_key, value.clone());
            }
        }
    }
}

pub fn nest(data: Value, key_to_nest: &str, path: &[String]) -> Result<Value, String> {
    match data {
        Value::Object(mut map) => {
            if let Some(val) = map.remove(key_to_nest) {
                let mut current_map = &mut map;

                for step in path {
                    if !current_map.contains_key(step) {
                        current_map.insert(step.clone(), json!({}));
                    }

                    // We need a way to get a mutable reference to the inner object
                    // This is slightly tricky with the borrow checker in a loop
                    // but since we just inserted it, it should be an object.
                    let entry = current_map.get_mut(step).unwrap();
                    if let Value::Object(inner) = entry {
                        current_map = inner;
                    } else {
                        return Err(format!("Cannot nest under non-object path: {}", step));
                    }
                }

                current_map.insert(key_to_nest.to_string(), val);
            }
            Ok(Value::Object(map))
        }
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr
                .into_iter()
                .map(|item| nest(item, key_to_nest, path))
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
    use std::collections::HashMap;

    #[test]
    fn test_rename_keys() {
        let data = json!([
            { "old_name": "Alice", "age": 30 },
            { "old_name": "Bob", "age": 25 }
        ]);

        let mut mapping = HashMap::new();
        mapping.insert("old_name".to_string(), "new_name".to_string());

        let res = rename_keys(data, &mapping).unwrap();
        let arr = res.as_array().unwrap();

        assert_eq!(arr[0].get("new_name").unwrap(), &json!("Alice"));
        assert_eq!(arr[0].get("age").unwrap(), &json!(30));
        assert!(arr[0].get("old_name").is_none());
    }

    #[test]
    fn test_flatten() {
        let data = json!({
            "a": 1,
            "b": {
                "c": 2,
                "d": {
                    "e": 3
                }
            }
        });

        let res = flatten(data, &Some(".".to_string())).unwrap();
        let map = res.as_object().unwrap();

        assert_eq!(map.get("a").unwrap(), &json!(1));
        assert_eq!(map.get("b.c").unwrap(), &json!(2));
        assert_eq!(map.get("b.d.e").unwrap(), &json!(3));
        assert!(map.get("b").is_none());
    }

    #[test]
    fn test_nest() {
        let data = json!({
            "name": "Alice",
            "details": "valuable info"
        });

        // Nest "details" under "meta.info"
        let path = vec!["meta".to_string(), "info".to_string()];
        let res = nest(data, "details", &path).unwrap();
        let map = res.as_object().unwrap();

        assert_eq!(map.get("name").unwrap(), &json!("Alice"));
        assert!(map.get("details").is_none());

        // meta.info.details should exist
        let meta = map.get("meta").unwrap().as_object().unwrap();
        let info = meta.get("info").unwrap().as_object().unwrap();
        assert_eq!(info.get("details").unwrap(), &json!("valuable info"));
    }
}
