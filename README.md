# Rust Payment Pulse

A live payment dashboard that receives Dodo Payments webhooks on a Rust backend, verifies them, and shows each payment in real time.

Built with Laravel Rust (beta) and SQLite.

## What it does

- Receives signed webhooks from Dodo Payments (test mode) at `POST /webhooks/dodo`
- Verifies every request with HMAC-SHA256 (Standard Webhooks) and rejects stale timestamps
- Rejects forged or tampered requests and counts them
- Ignores duplicate deliveries using the `webhook-id` header (idempotency)
- Stores events in SQLite and shows them on a live dashboard at `/wall`

## Run it locally

1. Install Rust, Node.js, Git and the Laravel CLI
2. `laravel migrate`
3. Set your Dodo test-mode webhook secret, then start the app:

```powershell
$env:DODO_WEBHOOK_SECRET = "whsec_..."
laravel dev
```

4. Expose it with a tunnel (for example `cloudflared tunnel --url http://127.0.0.1:8000`) and add `https://<tunnel>/webhooks/dodo` as a webhook endpoint in the Dodo dashboard (test mode)
5. Open http://127.0.0.1:8000/wall

## How a request flows

Dodo sends a signed POST, the route hands it to the webhook handler, the handler checks the signature and timestamp, a duplicate check runs on the webhook ID, the event is saved to SQLite, and the dashboard polls `/events` to display it.

Test mode only. Never commit your webhook secret.

## Screenshots

![Live wall](docs/wall.png)

![How it works](docs/architecture.png)
