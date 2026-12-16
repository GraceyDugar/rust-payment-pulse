use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, Mac};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};
use sha2::Sha256;

use std::sync::atomic::{AtomicU64, Ordering};
use crate::models::PaymentEvent;

pub static BLOCKED: AtomicU64 = AtomicU64::new(0);

fn signature_is_valid(secret: &str, id: &str, timestamp: &str, body: &[u8], header: &str) -> bool {
    let key_part = secret.strip_prefix("whsec_").unwrap_or(secret);
    let Ok(key) = STANDARD.decode(key_part) else { return false };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(&key) else { return false };
    mac.update(id.as_bytes());
    mac.update(b".");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);

    header
        .split_whitespace()
        .filter_map(|part| part.strip_prefix("v1,"))
        .filter_map(|sig| STANDARD.decode(sig).ok())
        .any(|sig| mac.clone().verify_slice(&sig).is_ok())
}

pub async fn dodo(request: Request) -> laravel::Result<Json<Value>> {
    let content = request.content().or_abort(400)?;
    let body: &[u8] = content.as_ref();
    let id = request.header("webhook-id").or_abort(400)?;
    let timestamp = request.header("webhook-timestamp").or_abort(400)?;
    let signature = request.header("webhook-signature").or_abort(400)?;
    let secret = std::env::var("DODO_WEBHOOK_SECRET").unwrap_or_default();

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let fresh = timestamp.parse::<i64>().map(|t| (now - t).abs() <= 300).unwrap_or(false);
    let valid = !secret.is_empty() && fresh && signature_is_valid(&secret, id, timestamp, body, signature);
    if !valid { BLOCKED.fetch_add(1, Ordering::Relaxed); }
    valid.then_some(()).or_abort(401)?;

    let payload: Value = serde_json::from_slice(body).ok().or_abort(400)?;
    let event_type = payload["type"].as_str().unwrap_or("unknown").to_string();
    let amount = payload["data"]["total_amount"].as_i64().unwrap_or(0);
    let currency = payload["data"]["currency"].as_str().unwrap_or("USD").to_string();

    PaymentEvent::first_or_create(
        PaymentEvent::webhook_id.eq(id),
        create!(PaymentEvent {
            event_type: event_type,
            amount: amount,
            currency: currency,
            ..
        }),
    )
    .await?;

    let stored = PaymentEvent::query().get().await?.len();
    Ok(Json(json!({ "received": true, "stored_events": stored })))
}

