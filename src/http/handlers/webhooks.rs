use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn dodo() -> Json<Value> {
    Json(json!({ "received": true }))
}
