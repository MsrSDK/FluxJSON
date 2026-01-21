use serde_json::{Value, Map, json};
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
        },
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr.into_iter().map(|item| rename_keys(item, mapping)).collect();
            Ok(Value::Array(new_arr?))
        },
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
        },
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr.into_iter().map(|item| flatten(item, separator)).collect();
            Ok(Value::Array(new_arr?))
        },
        _ => Ok(data),
    }
}

fn flatten_object(old_map: &Map<String, Value>, new_map: &mut Map<String, Value>, prefix: &str, sep: &str) {
    for (key, value) in old_map {
        let new_key = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{}{}{}", prefix, sep, key)
        };

        match value {
            Value::Object(inner_map) => {
                flatten_object(inner_map, new_map, &new_key, sep);
            },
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
        },
        Value::Array(arr) => {
            let new_arr: Result<Vec<Value>, String> = arr.into_iter().map(|item| nest(item, key_to_nest, path)).collect();
            Ok(Value::Array(new_arr?))
        },
        _ => Ok(data),
    }
}
