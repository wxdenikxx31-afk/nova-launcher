use serde_json::Value;
use std::sync::OnceLock;

const RAW: &str = include_str!("../../src/lib/demo/content.json");

pub fn get() -> &'static Value {
    static CONTENT: OnceLock<Value> = OnceLock::new();
    CONTENT.get_or_init(|| serde_json::from_str(RAW).expect("content.json is broken"))
}

pub fn list(key: &str) -> Vec<Value> {
    get()[key].as_array().cloned().unwrap_or_default()
}
