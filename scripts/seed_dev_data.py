#!/usr/bin/env python3
"""Seed a development API with the catalogue and gallery from the dcpower.ug site.

Goes through the HTTP API, so images land in the API's upload directory and every
record passes the same validation as the admin screens. Re-running is safe: products
and gallery entries whose slug already exists are skipped.

    ADMIN_EMAIL=... ADMIN_PASSWORD=... python3 scripts/seed_dev_data.py \
        [--api http://127.0.0.1:5000] [--site ../dcpower.ug]

Data: scripts/seed/products.json (exported from dcpower.ug/src/data/products.ts) and
scripts/seed/gallery.json (photos from dcpower.ug/public/images/gallery/dcpower).
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent
PRODUCT_FIELDS = {
    "slug", "sku", "name", "brand", "category", "price", "oldPrice", "stock", "summary",
    "description", "features", "specs", "warranty", "support", "installation",
    "applications", "paymentOptions", "featured", "active",
}


class Api:
    def __init__(self, base: str):
        self.base = base.rstrip("/")
        self.token: str | None = None

    def request(self, method: str, path: str, body=None, content_type="application/json"):
        data = None
        headers = {}
        if body is not None:
            data = body if isinstance(body, bytes) else json.dumps(body).encode()
            headers["Content-Type"] = content_type
        if self.token:
            headers["Authorization"] = f"Bearer {self.token}"
        req = urllib.request.Request(self.base + path, data=data, method=method, headers=headers)
        try:
            with urllib.request.urlopen(req, timeout=60) as response:
                raw = response.read()
                return response.status, json.loads(raw) if raw else None
        except urllib.error.HTTPError as error:
            raw = error.read()
            try:
                return error.code, json.loads(raw)
            except ValueError:
                return error.code, {"error": {"message": raw.decode(errors="replace")}}

    def list_all(self, path: str) -> list[dict]:
        items, offset = [], 0
        while True:
            status, body = self.request("GET", f"{path}?limit=100&offset={offset}")
            if status != 200:
                sys.exit(f"GET {path} failed: {status} {body}")
            items += body["data"]
            if not body["pagination"]["has_more"]:
                return items
            offset += 100


def image_type(data: bytes) -> str | None:
    if data.startswith(b"\xff\xd8\xff"):
        return "image/jpeg"
    if data.startswith(b"\x89PNG\r\n\x1a\n"):
        return "image/png"
    if data[:4] == b"RIFF" and data[8:12] == b"WEBP":
        return "image/webp"
    return None


def upload(api: Api, path: Path) -> str | None:
    if not path.is_file():
        print(f"  ! missing image {path}")
        return None
    data = path.read_bytes()
    kind = image_type(data)
    if kind is None or len(data) > 5 * 1024 * 1024:
        print(f"  ! skipped image (not JPEG/PNG/WebP or over 5 MiB): {path.name}")
        return None
    status, body = api.request("POST", "/api/v1/images", data, kind)
    if status != 201:
        print(f"  ! upload failed for {path.name}: {status} {body}")
        return None
    return body["data"]["id"]


def seed_products(api: Api, site: Path) -> dict[str, str]:
    products = json.loads((ROOT / "seed/products.json").read_text())
    existing = {p["slug"]: p for p in api.list_all("/api/v1/admin/products")}
    taken_skus = {p["sku"] for p in existing.values()}
    sku_counts = Counter(p.get("sku") for p in products if p.get("sku"))
    ids = {slug: p["id"] for slug, p in existing.items()}
    created = skipped = failed = 0
    for product in products:
        if product["slug"] in existing:
            skipped += 1
            continue
        body = {k: v for k, v in product.items() if k in PRODUCT_FIELDS}
        sku = body.get("sku")
        if sku and (sku_counts[sku] > 1 or sku in taken_skus):
            # The source reuses some model-family SKUs; the API needs them unique.
            n = 2
            while f"{sku}-{n}" in taken_skus:
                n += 1
            body["sku"] = sku = f"{sku}-{n}" if sku in taken_skus else sku
        if sku:
            taken_skus.add(sku)
        image_ids = []
        for image in product.get("images", []):
            image_id = upload(api, site / "public" / urllib.parse.unquote(image).lstrip("/"))
            if image_id:
                image_ids.append(image_id)
        body["images"] = image_ids
        body["imageId"] = image_ids[0] if image_ids else None
        status, response = api.request("POST", "/api/v1/products", body)
        if status == 201:
            ids[product["slug"]] = response["data"]["id"]
            created += 1
        else:
            failed += 1
            print(f"  ! product {product['slug']}: {status} {response}")
    print(f"products: {created} created, {skipped} already there, {failed} failed")
    return ids


def seed_gallery(api: Api, site: Path, product_ids: dict[str, str]) -> None:
    entries = json.loads((ROOT / "seed/gallery.json").read_text())
    existing = {e["slug"] for e in api.list_all("/api/v1/admin/gallery")}
    photos = site / "public/images/gallery/dcpower"
    created = skipped = failed = 0
    for entry in entries:
        if entry["slug"] in existing:
            skipped += 1
            continue
        media = []
        for item in entry["media"]:
            image_id = upload(api, photos / item["file"])
            if image_id:
                media.append({"type": "image", "stage": item["stage"], "image_id": image_id,
                              "alt": item["alt"], "caption": item.get("caption")})
        products = []
        for row in entry["kit"]:
            if row["product_slug"] in product_ids:
                products.append({"product_id": product_ids[row["product_slug"]], "quantity": row["quantity"]})
            else:
                print(f"  ! {entry['slug']}: unknown product {row['product_slug']}")
        body = {k: entry[k] for k in ("slug", "kind", "title", "summary", "story", "location",
                                       "system_size", "completed_on", "runs", "featured", "published")}
        body |= {"products": products, "media": media}
        status, response = api.request("POST", "/api/v1/admin/gallery", body)
        if status == 201:
            created += 1
        else:
            failed += 1
            print(f"  ! gallery {entry['slug']}: {status} {response}")
    print(f"gallery: {created} created, {skipped} already there, {failed} failed")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--api", default=os.environ.get("API_URL", "http://127.0.0.1:5000"))
    parser.add_argument("--site", default=str(ROOT.parents[1] / "dcpower.ug"),
                        help="checkout of the dcpower.ug site, for its images")
    args = parser.parse_args()
    site = Path(args.site).resolve()
    if not (site / "public/images").is_dir():
        sys.exit(f"{site}/public/images not found; pass --site")
    email, password = os.environ.get("ADMIN_EMAIL"), os.environ.get("ADMIN_PASSWORD")
    if not email or not password:
        sys.exit("Set ADMIN_EMAIL and ADMIN_PASSWORD")
    api = Api(args.api)
    status, body = api.request("POST", "/api/v1/admin/auth/login", {"email": email, "password": password})
    if status != 200:
        sys.exit(f"Admin login failed: {status} {body}")
    api.token = body["data"]["accessToken"]
    product_ids = seed_products(api, site)
    seed_gallery(api, site, product_ids)


if __name__ == "__main__":
    main()
