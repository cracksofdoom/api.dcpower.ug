FROM rust:1.99-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY assets ./assets
COPY openapi.json ./openapi.json
COPY api-client ./api-client
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home shop \
    && mkdir -p /data/uploads && chown -R shop:shop /data
COPY --from=build /app/target/release/dcpower-shop-api /usr/local/bin/dcpower-shop-api
USER shop
ENV LISTEN_ADDR=0.0.0.0:3000 UPLOAD_DIR=/data/uploads
EXPOSE 3000
CMD ["dcpower-shop-api"]
