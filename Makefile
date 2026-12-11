.DEFAULT_GOAL := help
.PHONY: help up down db-shell redis-shell migrate admin-create run dev check fmt fix test api-artifacts seed docker-build docker-run verify ready

help:
	@printf '%s\n' \
		'make up           Start the shop PostgreSQL and Redis services' \
		'make down         Stop services without deleting data' \
		'make db-shell     Open psql in the shop database' \
		'make redis-shell  Open redis-cli in the shop Redis' \
		'make migrate      Apply shop migrations' \
		'make admin-create  Prompt for a new admin email and password (or set EMAIL=...)' \
		'make run          Start the API' \
		'make docker-build Build the API Docker image' \
		'make docker-run   Build and run the API container with its services' \
		'make dev          Start services, migrate, and run the API' \
		'make fix          Auto-fix Clippy errors and format the code' \
		'make api-artifacts  Regenerate OpenAPI and API client files' \
		'make seed         Load dev products and gallery (needs ADMIN_EMAIL, ADMIN_PASSWORD)' \
		'make verify       Format check, Clippy, and tests' \
		'make ready        Fix, then verify'

up:
	docker compose up -d --build --wait

down:
	docker compose down

db-shell:
	docker compose exec db sh -c 'psql -U "$$POSTGRES_USER" -d "$$POSTGRES_DB"'

redis-shell:
	docker compose exec redis redis-cli

migrate:
	cargo run -- migrate

admin-create:
ifdef EMAIL
	cargo run -- admin-create "$(EMAIL)"
else
	cargo run -- admin-create
endif

run:
	cargo run

docker-build:
	docker build -t dcpower-shop-api .

docker-run:
	docker compose up -d --build

dev: up migrate
	cargo run

check:
	cargo check

fmt:
	cargo fmt

fix:
	cargo clippy --fix --allow-dirty --allow-staged --all-targets
	cargo fmt

test:
	cargo test --workspace

api-artifacts:
	python3 scripts/generate_api_artifacts.py

seed:
	python3 scripts/seed_dev_data.py

verify:
	python3 scripts/generate_api_artifacts.py --check
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test --workspace

ready: fix verify
