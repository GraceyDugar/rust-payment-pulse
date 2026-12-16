use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PaymentEvent {
    pub id: u64,
    pub webhook_id: String,
    pub event_type: String,
    pub amount: i64,
    pub currency: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
