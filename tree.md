.
├── API-CONTRACT.md
├── api-guide.md
├── Cargo.lock
├── Cargo.toml
├── compose.yaml
├── crates
│   └── contributions-domain
│       ├── Cargo.toml
│       └── src
│           └── lib.rs
├── deny.toml
├── Dockerfile
├── docs
│   ├── api.md
│   ├── architecture.md
│   ├── best-practices-audit.md
│   └── README.md
├── Makefile
├── README.md
├── sqlx.toml
├── src
│   ├── auth
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model
│   │   │   ├── contribution_auth.rs
│   │   │   ├── login_log.rs
│   │   │   ├── mod.rs
│   │   │   ├── password_reset.rs
│   │   │   └── session.rs
│   │   ├── repository
│   │   │   ├── contribution_auth.rs
│   │   │   ├── login_log.rs
│   │   │   ├── mod.rs
│   │   │   ├── password_reset.rs
│   │   │   └── session.rs
│   │   ├── routes.rs
│   │   └── service
│   │       ├── auth.rs
│   │       ├── contribution_auth.rs
│   │       ├── mod.rs
│   │       ├── rbac.rs
│   │       └── redis.rs
│   ├── bootstrap.rs
│   ├── church
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   ├── config.rs
│   ├── contribution
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   └── service.rs
│   ├── controller
│   │   └── mod.rs
│   ├── file
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   ├── health
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   └── routes.rs
│   ├── http
│   │   ├── auth.rs
│   │   ├── contribution.rs
│   │   ├── mod.rs
│   │   ├── response.rs
│   │   └── validated_json.rs
│   ├── main.rs
│   ├── member
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   ├── migration
│   │   ├── m20260902_000001_initial_schema.rs
│   │   ├── m20261116_000002_files.rs
│   │   ├── m20261116_000003_api_hardening.rs
│   │   ├── m20261117_000004_notes.rs
│   │   ├── m20261117_000005_contributions.rs
│   │   ├── m20261118_000006_auth_verification.rs
│   │   ├── m20261118_000007_payment_collections.rs
│   │   └── mod.rs
│   ├── model
│   │   └── mod.rs
│   ├── note
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   ├── openapi.rs
│   ├── payment
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service
│   │       ├── marz_pay.rs
│   │       ├── mod.rs
│   │       └── payment.rs
│   ├── pledge
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   ├── project
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   ├── repository
│   │   └── mod.rs
│   ├── routes
│   │   └── mod.rs
│   ├── scheduler
│   │   ├── controller.rs
│   │   ├── executor.rs
│   │   ├── mod.rs
│   │   ├── routes.rs
│   │   └── task_scheduler.rs
│   ├── service
│   │   └── mod.rs
│   ├── system_config
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   └── routes.rs
│   ├── task
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model
│   │   │   ├── mod.rs
│   │   │   ├── scheduler_task.rs
│   │   │   ├── task_execution.rs
│   │   │   └── task.rs
│   │   ├── repository
│   │   │   ├── mod.rs
│   │   │   ├── scheduler.rs
│   │   │   └── task.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   ├── tests
│   │   ├── database.rs
│   │   └── mod.rs
│   ├── user
│   │   ├── controller.rs
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── repository.rs
│   │   ├── routes.rs
│   │   └── service.rs
│   └── utils
│       ├── mail.rs
│       └── mod.rs
├── tree.md
└── tree.txt

35 directories, 140 files
