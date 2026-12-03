# Project layout

```text
.
├── Cargo.toml
├── Dockerfile
├── Makefile
├── README.md
├── openapi.json
├── api-client/      Postman collection and local environment
├── compose.yaml
├── migrations/
│   ├── 20261203000001_initial.sql
│   ├── 20261203000002_product_catalog.sql
│   └── 20261203000003_admin_users.sql
├── products.md
└── src/
    ├── auth/           Admin login, sessions, and user provisioning
    ├── file/           Product image uploads and downloads
    ├── health/         PostgreSQL and Redis health check
    ├── inventory/      Stock adjustments and movement history
    ├── notification/   SMS and email outbox
    ├── openapi.rs       OpenAPI and Postman artifact routes
    ├── order/          Checkout and order management
    ├── payment/        Payment reconciliation and admin views
    ├── product/        Catalog models and endpoints
    ├── config.rs       Environment configuration
    ├── http.rs         API errors and admin bearer authentication
    └── main.rs         Startup and router composition
```

The SQL migrations and project configuration stay at the repository root. Runtime feature code lives under `src/`.
