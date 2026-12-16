use laravel::prelude::*;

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
