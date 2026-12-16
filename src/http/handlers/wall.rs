use std::sync::atomic::Ordering;

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::webhooks::BLOCKED;
use crate::models::PaymentEvent;

pub async fn show() -> Response {
    let title = "Rust Payment Pulse";
    view("wall", data! { title }).into_response()
}

pub async fn events() -> laravel::Result<Json<Vec<PaymentEvent>>> {
    let mut events = PaymentEvent::query().order_by(PaymentEvent::id).get().await?;
    events.reverse();
    Ok(Json(events))
}

pub async fn stats() -> Json<Value> {
    Json(json!({ "blocked": BLOCKED.load(Ordering::Relaxed) }))
}
