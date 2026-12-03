# DC Power solar shop API

Rust/Axum, PostgreSQL, and Redis API for a solar product catalog, stock management, guest checkout, MTN and Airtel mobile money through MarzPay, cash on delivery, image uploads, and order notifications.

## Start locally

1. Run `make up` to start PostgreSQL and Redis.
2. Copy `.env.example` to `.env`, set `POSTGRES_PASSWORD` to a private value, and set the same password in `DATABASE_URL` (URL-encode special characters there). Compose reads `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB`, `POSTGRES_PORT`, and `REDIS_PORT` from `.env`. Keep `DATABASE_URL` and `REDIS_URL` aligned with those settings. If the PostgreSQL volume already exists, keep its original user and password; changing Compose variables does not update an initialized database.
3. Run `make migrate`, then `make admin-create` and enter an email and a password of at least 12 characters at the prompts. You can also supply the email with `make admin-create EMAIL=you@example.com`.
4. Run `make run`. The local `.env.example` listens on `127.0.0.1:5000`; `make dev` starts services, migrates, and runs the API.
5. Check `GET /health`; it verifies PostgreSQL and Redis.

## API specification and test clients

The API serves its OpenAPI 3.0 JSON at `GET /openapi.json`. It also serves the [Postman collection](api-client/dc-power.postman_collection.json) at `GET /postman/collection.json` and the [local environment](api-client/dc-power.local.postman_environment.json) at `GET /postman/environment.json`. The same files can be imported directly from the repository.

In Postman, import the collection and environment JSON files and select **DC Power Local**. In Bruno, use **Import Collection** for the Postman v2.1 collection, then import the Postman environment JSON in the collection's environment settings. Set `adminEmail` and `adminPassword` in the imported environment, then run **Admin login**. Its response script saves `adminToken`; product creation, checkout, and image upload save their IDs for later requests. You can also import `openapi.json` directly as an API specification.

The image upload request needs a PNG file selected as its raw request body. The MarzPay webhook request needs a valid signature computed from the exact body and configured webhook secret; it is included for provider integration testing. Change `idempotencyKey` for each new checkout. Run `make api-artifacts` after changing the endpoint list in `scripts/generate_api_artifacts.py`.

Prices and totals are integer **UGX**. A product's `price` may be `null`; those products cannot be checked out. The API never accepts a client supplied total; checkout reads current product prices and reserves stock inside a transaction. Admin endpoints require `Authorization: Bearer <accessToken>` from admin login. Tokens expire after 24 hours and logout revokes them. Public checkout is for guests and requires a random UUID in `Idempotency-Key`; reuse the same key only when retrying the same order.

## Endpoints

| Method | Path | Access | Purpose |
| --- | --- | --- | --- |
| POST | `/api/v1/admin/auth/login` | Public | Exchange admin email and password for an access token |
| GET | `/api/v1/admin/auth/me` | Admin | View current admin user |
| POST | `/api/v1/admin/auth/logout` | Admin | Revoke current token |
| GET | `/api/v1/products` | Public | Active products; `category`, `q`, `limit`, `offset` filters |
| GET | `/api/v1/products/{id}` | Public | Active product |
| GET | `/api/v1/products/slug/{slug}` | Public | Active product by slug |
| GET | `/api/v1/admin/products` | Admin | All products, including inactive |
| POST | `/api/v1/products` | Admin | Create a product |
| PUT | `/api/v1/products/{id}` | Admin | Replace product details |
| DELETE | `/api/v1/products/{id}` | Admin | Deactivate a product |
| POST | `/api/v1/admin/products/{id}/inventory` | Admin | Adjust stock with `delta` and `reason` |
| GET | `/api/v1/admin/products/{id}/inventory` | Admin | Recent stock movements |
| POST | `/api/v1/images` | Admin | Upload raw JPEG, PNG, or WebP bytes with matching `Content-Type`; maximum 5 MiB |
| GET | `/api/v1/images/{id}` | Public | Image bytes |
| POST | `/api/v1/orders` | Public | Place an order, reserve stock, request mobile collection if applicable |
| GET | `/api/v1/orders/{id}` | Order key | Check an order with `X-Order-Key` set to its checkout idempotency UUID |
| GET | `/api/v1/admin/orders` | Admin | Recent orders |
| GET | `/api/v1/admin/orders/{id}` | Admin | Order and line items |
| GET | `/api/v1/admin/payments` | Admin | Paginated payment status for orders |
| GET | `/api/v1/admin/payments/{id}` | Admin | Payment and order details |
| POST | `/api/v1/admin/orders/{id}/cancel` | Admin | Cancel and restore stock if payment is not in progress or paid |
| POST | `/api/v1/admin/orders/{id}/fulfill` | Admin | Mark confirmed order fulfilled |
| POST | `/api/v1/admin/orders/{id}/payment/initiate` | Admin | Initiate a pending mobile payment |
| POST | `/api/v1/admin/orders/{id}/payment/refresh` | Admin | Reconcile status with MarzPay |
| POST | `/api/v1/admin/orders/{id}/payment/cash` | Admin | Record cash collected for a cash on delivery order |
| POST | `/api/v1/payments/webhooks/marzpay` | Signed callback | Verify MarzPay HMAC and reconcile status |
| GET | `/api/v1/admin/notifications` | Admin | Recent notification attempts |
| POST | `/api/v1/admin/notifications/{id}/retry` | Admin | Retry an unsent notification |

### Example product and checkout

First log in and set `ADMIN_TOKEN` to the `accessToken` in the response:

```sh
curl -X POST http://localhost:5000/api/v1/admin/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"you@example.com","password":"your-admin-password"}'
```

```sh
curl -X POST http://localhost:5000/api/v1/products \
  -H "Authorization: Bearer $ADMIN_TOKEN" -H 'Content-Type: application/json' \
  -d '{"slug":"panel-450","sku":"PANEL-450","name":"450 W solar panel","brand":"DC Power","category":"Solar Panels & Lighting","price":550000,"stock":{"status":"out_of_stock","quantity":0},"summary":"450 W solar panel","description":"Monocrystalline","specs":[["Power","450 W"]],"images":[]}'

curl -X POST http://localhost:5000/api/v1/admin/products/PRODUCT_UUID/inventory \
  -H "Authorization: Bearer $ADMIN_TOKEN" -H 'Content-Type: application/json' \
  -d '{"delta":10,"reason":"opening stock"}'

curl -X POST http://localhost:5000/api/v1/orders \
  -H 'Content-Type: application/json' \
  -H 'Idempotency-Key: 8b72da9c-d751-4459-b5ed-c752dc4d4cb5' \
  -d '{"customer_name":"Amina","customer_email":"amina@example.com","customer_phone":"0772123456","delivery_address":"Kampala","payment_method":"cash_on_delivery","items":[{"product_id":"PRODUCT_UUID","quantity":1}]}'
```

`payment_method` is `mtn`, `airtel`, or `cash_on_delivery`. Mobile money orders start as `pending_payment`; cash on delivery orders start as `confirmed`. Stock is reserved when the order is accepted. Provider success confirms a mobile money order. An order cannot be cancelled while a collection may still be processing. If the provider request times out before returning a transaction ID, the order remains `initiating` for manual reconciliation to avoid a duplicate charge.

## Integrations

- Set `MARZPAY_BASE_URL`, `MARZPAY_API_KEY`, `MARZPAY_API_SECRET`, `MARZPAY_WEBHOOK_SECRET`, and a public HTTPS `PUBLIC_BASE_URL` for mobile money. The collection adapter follows the supplied MarzPay example. Callbacks require `X-MarzPay-Timestamp` and `X-MarzPay-Signature: v1=<hex HMAC-SHA256>` over `timestamp + "." + raw body`. The handler checks the timestamp and then fetches provider details before changing an order.
- Set `SMS_USERNAME`, `SMS_PASSWORD`, and `SMS_SENDER_ID` for EgoSMS. The worker sends the `SendSms` JSON shape from the supplied notification example.
- Set `MAILGUN_DOMAIN`, `MAILGUN_API_KEY`, and `MAIL_FROM` for order email. SMS and email jobs are written to the database with the order and retried with backoff. Unconfigured channels remain visible in the admin notification list until configured.
- Uploaded images live in `UPLOAD_DIR`; back up that directory alongside PostgreSQL. Upload an image first, then put its UUID in a product's `imageId`. The product's `images` array can also hold catalog image paths or URLs.

Product responses follow the fields in [products.md](products.md): `slug`, `brand`, `category`, nullable `price` and `oldPrice`, `stock`, `summary`, `features`, `specs`, `images`, `paymentOptions`, and the other optional catalog details. UUID `id` remains the stable reference for inventory and orders. `stock.quantity` reflects the current sellable quantity. `make redis-shell` opens the local Redis CLI; set `REDIS_URL` to use another Redis instance.

## Code layout

Active features live under `src/`. `src/auth/` handles admin credentials and Redis backed sessions, `src/config.rs` loads environment configuration, `src/http.rs` handles API errors and admin authentication, and `migrations/` defines the PostgreSQL schema.
