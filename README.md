# DC Power solar shop API

Rust/Axum, PostgreSQL, and Redis API for a solar product catalog, stock management, customer accounts and guest checkout, MTN and Airtel mobile money through MarzPay, cash on delivery, image uploads, and PDF invoices and receipts.

## Start locally

1. Run `make up` to start PostgreSQL and Redis.
2. Copy `.env.example` to `.env`, set `POSTGRES_PASSWORD` to a private value, and set the same password in `DATABASE_URL` (URL-encode special characters there). Set `JWT_SECRET` to a random value of at least 32 characters. Compose reads `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB`, `POSTGRES_PORT`, and `REDIS_PORT` from `.env`. Keep `DATABASE_URL` and `REDIS_URL` aligned with those settings. If the PostgreSQL volume already exists, keep its original user and password; changing Compose variables does not update an initialized database.
3. Run `make migrate`, then `make admin-create` and enter an email and a password of at least 12 characters at the prompts. You can also supply the email with `make admin-create EMAIL=you@example.com`.
4. Run `make run`. The local `.env.example` listens on `127.0.0.1:5000` and uses that same address for generated links; `make dev` starts services, migrates, and runs the API.
5. Check `GET /health`; it verifies PostgreSQL and Redis.

## API specification and test clients

The API serves its OpenAPI 3.0 JSON at `GET /openapi.json`. It also serves the [Postman collection](api-client/dc-power.postman_collection.json) at `GET /postman/collection.json` and the [local environment](api-client/dc-power.local.postman_environment.json) at `GET /postman/environment.json`. The same files can be imported directly from the repository.

In Postman, import the collection and environment JSON files and select **DC Power Local**. In Bruno, use **Import Collection** for the Postman v2.1 collection, then import the Postman environment JSON in the collection's environment settings. Set `adminEmail` and `adminPassword`, then run **Admin login**. Customers can run **Register customer** or **Customer login**. Response scripts save the JWTs and created IDs. You can also import `openapi.json` directly as an API specification.

The image upload request needs a PNG file selected as its raw request body. The MarzPay webhook request needs a valid signature computed from the exact body and configured webhook secret; it is included for provider integration testing. Change `idempotencyKey` for each new checkout. For admin writes, enable the optional `Idempotency-Key` header and use a fresh UUID for each distinct request. Run `make api-artifacts` after changing the endpoint list in `scripts/generate_api_artifacts.py`.

Prices and totals are integer **UGX**. A product's `price` may be `null`; those products cannot be checked out. The API never accepts a client supplied total; checkout reads current product prices and reserves stock inside a transaction. Admin and customer endpoints require their respective JWT in `Authorization: Bearer <accessToken>`. Tokens expire after 24 hours and logout revokes them. Checkout accepts a customer JWT or can be used as a guest. It requires a random UUID in `Idempotency-Key`; reuse the same key only when retrying the same order. All JSON successes use `data`; paginated lists add `pagination` with `limit`, `offset`, `total`, and `has_more`. Errors use `error.code` and a plain-language `error.message`.

## Endpoints

| Method | Path | Access | Purpose |
| --- | --- | --- | --- |
| POST | `/api/v1/admin/auth/login` | Public | Exchange admin email and password for an access token |
| GET | `/api/v1/admin/auth/me` | Admin | View current admin user |
| POST | `/api/v1/admin/auth/logout` | Admin | Revoke current token |
| POST | `/api/v1/auth/register` | Public | Create customer account and receive a JWT |
| POST | `/api/v1/auth/login` | Public | Customer login |
| GET, POST | `/api/v1/auth/me`, `/api/v1/auth/logout` | Customer | View account or revoke token |
| GET | `/api/v1/me/orders`, `/api/v1/me/orders/{id}` | Customer | Own orders |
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
| POST | `/api/v1/orders/{id}/payment` | Order key or customer | Pay a mobile money order: send `{"phone_number":"0772123456"}` to push an MTN or Airtel prompt to that number |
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
| POST | `/api/v1/admin/notifications/{id}/retry` | Admin | Queue an unsent notification now or resend a delivered one; cancelled orders and void documents are excluded. Use a new `Idempotency-Key` for each deliberate resend. |
| GET / POST | `/api/v1/admin/invoices`, `/api/v1/admin/orders/{order_id}/invoice` | Admin | List or issue invoices |
| GET, PUT, DELETE | `/api/v1/admin/invoices/{id}` | Admin | Read, edit notes/status, or void invoice |
| GET | `/api/v1/admin/invoices/{id}/pdf` | Admin | Download invoice PDF |
| GET / POST | `/api/v1/admin/receipts`, `/api/v1/admin/orders/{order_id}/receipt` | Admin | List or issue receipts |
| GET, PUT, DELETE | `/api/v1/admin/receipts/{id}` | Admin | Read, edit notes/status, or void receipt |
| GET | `/api/v1/admin/receipts/{id}/pdf` | Admin | Download receipt PDF |
| GET | `/api/v1/me/invoices`, `/api/v1/me/receipts` and `/{id}`, `/{id}/pdf` | Customer | Own issued documents |
| GET | `/api/v1/documents/{kind}/{id}/pdf?token=...` | Signed link | PDF link delivered by SMS or email |
| GET | `/s/{code}` | Public | Redirect a short notification link to its signed PDF URL |

### Example product and checkout

First log in and set `ADMIN_TOKEN` to the `accessToken` in the response:

```sh
curl -X POST http://127.0.0.1:5000/api/v1/admin/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"you@example.com","password":"your-admin-password"}'
```

```sh
curl -X POST http://127.0.0.1:5000/api/v1/products \
  -H "Authorization: Bearer $ADMIN_TOKEN" -H 'Content-Type: application/json' \
  -d '{"slug":"panel-450","sku":"PANEL-450","name":"450 W solar panel","brand":"DC Power","category":"Solar Panels & Lighting","price":550000,"stock":{"status":"out_of_stock","quantity":0},"summary":"450 W solar panel","description":"Monocrystalline","specs":[["Power","450 W"]],"images":[]}'

curl -X POST http://127.0.0.1:5000/api/v1/admin/products/PRODUCT_UUID/inventory \
  -H "Authorization: Bearer $ADMIN_TOKEN" -H 'Content-Type: application/json' \
  -d '{"delta":10,"reason":"opening stock"}'

curl -X POST http://127.0.0.1:5000/api/v1/orders \
  -H 'Content-Type: application/json' \
  -H 'Idempotency-Key: 8b72da9c-d751-4459-b5ed-c752dc4d4cb5' \
  -d '{"customer_name":"Amina","customer_email":"amina@example.com","customer_phone":"0772123456","delivery_address":"Kampala","payment_method":"cash_on_delivery","items":[{"product_id":"PRODUCT_UUID","quantity":1}]}'
```

`payment_method` is `mtn`, `airtel`, or `cash_on_delivery`. Mobile money orders start as `pending_payment`; the customer then enters the number to charge with `POST /api/v1/orders/{id}/payment`, which can be retried after a failed payment (at most 5 prompts per order in 15 minutes). cash on delivery orders start as `confirmed`. Stock is reserved when the order is accepted. Provider success confirms a mobile money order. An order cannot be cancelled while a collection may still be processing. If the provider request times out before returning a transaction ID, the order remains `initiating` for manual reconciliation to avoid a duplicate charge.

Each order receives an `order_no` such as `ORD-2026-00000001`. Checkout automatically issues an invoice (`INV-...`); confirmed payment automatically issues a receipt (`RCT-...`). Both are stored in PostgreSQL and rendered as PDFs on download, with business details, customer details, line items, and UGX totals. Admins can list, inspect, update notes/status, and void documents. DELETE voids a financial document; it does not erase its history. A void document cannot be downloaded. Document issue is unique per order and safe to retry. Guest customers receive a signed PDF link; registered customers can also use their JWT to access their own documents.

## Integrations

- Set `MARZPAY_BASE_URL`, `MARZPAY_API_KEY`, `MARZPAY_API_SECRET`, `MARZPAY_WEBHOOK_SECRET`, and a public HTTPS `PUBLIC_BASE_URL` for mobile money. The collection adapter follows the supplied MarzPay example. Callbacks require `X-MarzPay-Timestamp` and `X-MarzPay-Signature: v1=<hex HMAC-SHA256>` over `timestamp + "." + raw body`. The handler checks the timestamp and then fetches provider details before changing an order.
- Set `SMS_USERNAME`, `SMS_PASSWORD`, and `SMS_SENDER_ID` for EgoSMS. The worker sends the `SendSms` JSON shape from the supplied notification example.
- The API shortens signed PDF links in SMS and email to `/s/{code}` before delivery. Opening that path redirects to the original document. Short links are stored in PostgreSQL and reused on delivery retries. Set `PUBLIC_BASE_URL` to the API's public HTTPS address so customers can open them.
- `127.0.0.1` works only on the computer running the API. Before sending links to customers or opening them on another device, set `PUBLIC_BASE_URL` to the API's reachable HTTPS origin and restart the API. Previously sent emails and stored short links keep their original address; generate replacement links for them.
- Set `SMTP_HOST=smtp.gmail.com`, `SMTP_PORT=587`, `SMTP_USERNAME` to your full Gmail address, `SMTP_PASSWORD` to your Google app password, and `SMTP_FROM` to the sending address. Spaces pasted into the app password are removed before authentication. Restart the API after changing `.env`; configuration is loaded at startup. The notification worker uses Lettre with STARTTLS and includes the PDF attachment in invoice and receipt emails. Creating an order queues an invoice email when a customer email address is supplied; issuing a receipt queues a receipt email. SMS includes the order number and a signed PDF link. Set `PUBLIC_BASE_URL` to the public HTTPS address so phone links work, and configure `BUSINESS_NAME`, `BUSINESS_ADDRESS`, `BUSINESS_PHONE`, `BUSINESS_EMAIL`, and optional `BUSINESS_TIN` for the printed documents. SMS and email jobs are written with the order and retried with backoff. Unconfigured channels remain visible in the admin notification list until configured.
- Uploaded images live in `UPLOAD_DIR`; back up that directory alongside PostgreSQL. Upload an image first, then put its UUID in a product's `imageId`. The product's `images` array can also hold catalog image paths or URLs.

Product responses follow the fields in [products.md](products.md): `slug`, `brand`, `category`, nullable `price` and `oldPrice`, `stock`, `summary`, `features`, `specs`, `images`, `paymentOptions`, and the other optional catalog details. UUID `id` remains the stable reference for inventory and orders. `stock.quantity` reflects the current sellable quantity. `make redis-shell` opens the local Redis CLI; set `REDIS_URL` to use another Redis instance.

## Code layout

Active features live under `src/`. `src/auth/` and `src/customer/` handle JWT accounts, `src/document/` handles invoices and receipts, `src/config.rs` loads environment configuration, `src/http.rs` handles responses and errors, and `migrations/` defines the PostgreSQL schema. Redis stores JWT revocations, login limits, and retry responses for keyed admin mutations; checkout idempotency is stored in PostgreSQL.
