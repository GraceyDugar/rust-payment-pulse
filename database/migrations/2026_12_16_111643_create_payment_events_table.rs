use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_events", |table| {
            table.id();
            table.string("webhook_id").unique();
            table.string("event_type");
            table.big_integer("amount");
            table.string("currency");
            table.timestamps();
        })
        .await
}
