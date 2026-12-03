# DC Power solar shop API

Rust/Axum and PostgreSQL API for a solar product catalog, stock management, guest checkout, MTN and Airtel mobile money through MarzPay, cash on delivery, image uploads, and order notifications.

## Start locally

1. Run `docker compose up -d db`.
2. Copy `.env.example` to `.env` and replace `ADMIN_API_KEY` with a random value of at least 32 characters.
3. Run `cargo run`. Database migrations run at startup. The server listens on `127.0.0.1:3000` by default.
4. Check `GET /health`.

Prices and totals are integer **UGX**. The API never accepts a client supplied total; checkout reads current product prices and reserves stock inside a transaction. Admin endpoints require `X-Admin-Key`. Keep that key on a trusted backend, away from browsers. Public checkout is for guests and requires a random UUID in `Idempotency-Key`; reuse the same key only when retrying the same order.

## Endpoints

| Method | Path | Access | Purpose |
| --- | --- | --- | --- |
| GET | `/api/v1/products` | Public | Active products; `category`, `q`, `limit`, `offset` filters |
| GET | `/api/v1/products/{id}` | Public | Active product |
| GET | `/api/v1/admin/products` | Admin | All products, including inactive |
| POST | `/api/v1/products` | Admin | Create a product |
| PUT | `/api/v1/products/{id}` | Admin | Replace product details |
| DELETE | `/api/v1/products/{id}` | Admin | Deactivate a product |
| POST | `/api/v1/admin/products/{id}/inventory` | Admin | Adjust stock with `delta` and `reason` |
| GET | `/api/v1/admin/products/{id}/inventory` | Admin | Recent stock movements |
| POST | `/api/v1/images` | Admin | Upload raw JPEG, PNG, or WebP bytes with matching `Content-Type`; maximum 5 MiB |
| GET | `/api/v1/images/{id}` | Public | Image bytes |
| POST | `/api/v1/orders` | Public | Place an order, reserve stock, request mobile collection if applicable |
| GET | `/api/v1/admin/orders` | Admin | Recent orders |
| GET | `/api/v1/admin/orders/{id}` | Admin | Order and line items |
| POST | `/api/v1/admin/orders/{id}/cancel` | Admin | Cancel and restore stock if payment is not in progress or paid |
| POST | `/api/v1/admin/orders/{id}/fulfill` | Admin | Mark confirmed order fulfilled |
| POST | `/api/v1/admin/orders/{id}/payment/initiate` | Admin | Initiate a pending mobile payment |
| POST | `/api/v1/admin/orders/{id}/payment/refresh` | Admin | Reconcile status with MarzPay |
| POST | `/api/v1/admin/orders/{id}/payment/cash` | Admin | Record cash collected for a cash on delivery order |
| POST | `/api/v1/payments/webhooks/marzpay` | Signed callback | Verify MarzPay HMAC and reconcile status |
| GET | `/api/v1/admin/notifications` | Admin | Recent notification attempts |
| POST | `/api/v1/admin/notifications/{id}/retry` | Admin | Retry an unsent notification |

### Example product and checkout

```sh
curl -X POST http://localhost:3000/api/v1/products \
  -H "X-Admin-Key: $ADMIN_API_KEY" -H 'Content-Type: application/json' \
  -d '{"sku":"PANEL-450","name":"450 W solar panel","description":"Monocrystalline","category":"panels","price_ugx":550000,"active":true}'

curl -X POST http://localhost:3000/api/v1/admin/products/PRODUCT_UUID/inventory \
  -H "X-Admin-Key: $ADMIN_API_KEY" -H 'Content-Type: application/json' \
  -d '{"delta":10,"reason":"opening stock"}'

curl -X POST http://localhost:3000/api/v1/orders \
  -H 'Content-Type: application/json' \
  -H 'Idempotency-Key: 8b72da9c-d751-4459-b5ed-c752dc4d4cb5' \
  -d '{"customer_name":"Amina","customer_email":"amina@example.com","customer_phone":"0772123456","delivery_address":"Kampala","payment_method":"cash_on_delivery","items":[{"product_id":"PRODUCT_UUID","quantity":1}]}'
```

`payment_method` is `mtn`, `airtel`, or `cash_on_delivery`. Mobile money orders start as `pending_payment`; cash on delivery orders start as `confirmed`. Stock is reserved when the order is accepted. Provider success confirms a mobile money order. An order cannot be cancelled while a collection may still be processing. If the provider request times out before returning a transaction ID, the order remains `initiating` for manual reconciliation to avoid a duplicate charge.

## Integrations

- Set `MARZPAY_BASE_URL`, `MARZPAY_API_KEY`, `MARZPAY_API_SECRET`, `MARZPAY_WEBHOOK_SECRET`, and a public HTTPS `PUBLIC_BASE_URL` for mobile money. The collection adapter follows the supplied MarzPay example. Callbacks require `X-MarzPay-Timestamp` and `X-MarzPay-Signature: v1=<hex HMAC-SHA256>` over `timestamp + "." + raw body`. The handler checks the timestamp and then fetches provider details before changing an order.
- Set `SMS_USERNAME`, `SMS_PASSWORD`, and `SMS_SENDER_ID` for EgoSMS. The worker sends the `SendSms` JSON shape from the supplied notification example.
- Set `MAILGUN_DOMAIN`, `MAILGUN_API_KEY`, and `MAIL_FROM` for order email. SMS and email jobs are written to the database with the order and retried with backoff. Unconfigured channels remain visible in the admin notification list until configured.
- Uploaded images live in `UPLOAD_DIR`; back up that directory alongside PostgreSQL. Upload an image first, then put its UUID in a product's `image_id`.

## Code layout

Every feature under `src/` has `model.rs`, `controller.rs`, `routes.rs`, `repository.rs`, and `service.rs`, following the attached `tree.md` module convention. `src/config.rs` loads environment configuration, `src/http.rs` handles API errors and admin authentication, and `migrations/` defines the PostgreSQL schema.
