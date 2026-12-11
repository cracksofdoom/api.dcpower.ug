#!/usr/bin/env python3
"""Generate OpenAPI, Postman collection, and local environment from one endpoint list."""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "api-client"
OUT.mkdir(exist_ok=True)


def ref(name):
    return {"$ref": f"#/components/schemas/{name}"}


def array(item):
    return {"type": "array", "items": item}


def obj(properties, required=(), **extra):
    return {"type": "object", "properties": properties, "required": list(required), **extra}


string = {"type": "string"}
uuid = {"type": "string", "format": "uuid"}
datetime = {"type": "string", "format": "date-time"}
integer = {"type": "integer", "format": "int64"}
nullable_string = {"type": "string", "nullable": True}
nullable_integer = {"type": "integer", "format": "int64", "nullable": True}
nullable_uuid = {"type": "string", "format": "uuid", "nullable": True}

categories = [
    "Solar Panels & Lighting", "Solar Lights", "Solar Street Lights", "Solar Flood Lights",
    "Batteries & Energy Storage", "Commercial & Industrial Solar",
    "Complete Solar Systems & Kits", "Inverters, Chargers & MPPTs",
    "Monitoring & Communication Accessories",
]

schemas = {
    "Error": obj({"error": obj({"code": string, "message": string}, ["code", "message"])}, ["error"]),
    "Pagination": obj({"limit": integer, "offset": integer, "total": integer, "has_more": {"type": "boolean"}}, ["limit", "offset", "total", "has_more"]),
    "AdminUser": obj({"id": uuid, "email": {"type": "string", "format": "email"}}, ["id", "email"]),
    "AdminLoginInput": obj({"email": {"type": "string", "format": "email"}, "password": string}, ["email", "password"], additionalProperties=False),
    "AdminLoginOutput": obj({"accessToken": string, "expiresIn": integer, "user": ref("AdminUser")}, ["accessToken", "expiresIn", "user"]),
    "CustomerUser": obj({"id": uuid, "email": {"type": "string", "format": "email"}, "phone": nullable_string}, ["id", "email", "phone"]),
    "CustomerRegisterInput": obj({"email": {"type": "string", "format": "email"}, "phone": nullable_string, "password": string}, ["email", "password"], additionalProperties=False),
    "CustomerLoginOutput": obj({"accessToken": string, "expiresIn": integer, "user": ref("CustomerUser")}, ["accessToken", "expiresIn", "user"]),
    "Stock": obj({"status": {"type": "string", "enum": ["in_stock", "out_of_stock", "pre_order"]}, "quantity": {"type": "integer", "format": "int64", "minimum": 0}}, ["status"], additionalProperties=False),
    "PaymentOption": obj({"name": string, "description": string, "payments": {"type": "integer", "minimum": 1}, "amountPerPayment": {"type": "integer", "format": "int64", "minimum": 1}}, ["name", "description"], additionalProperties=False),
    "SpecPair": {"type": "array", "items": string, "minItems": 2, "maxItems": 2},
}
product_props = {
    "slug": string, "sku": string, "name": string, "brand": string,
    "category": {"type": "string", "enum": categories}, "price": nullable_integer,
    "oldPrice": nullable_integer, "stock": ref("Stock"), "summary": string,
    "description": string, "features": array(string), "specs": array(ref("SpecPair")),
    "images": array(string), "warranty": nullable_string, "support": nullable_string,
    "installation": array(string), "applications": array(string),
    "paymentOptions": array(ref("PaymentOption")), "featured": {"type": "boolean"},
    "active": {"type": "boolean"}, "imageId": nullable_uuid,
}
schemas["ProductInput"] = obj(product_props, ["slug", "name", "brand", "category", "summary", "description"], additionalProperties=False)
schemas["Product"] = obj({"id": uuid, **product_props, "createdAt": datetime, "updatedAt": datetime},
    ["id", "slug", "name", "brand", "category", "price", "oldPrice", "stock", "sku", "summary", "description", "features", "specs", "images", "paymentOptions", "featured", "active", "createdAt", "updatedAt"])
schemas["InventoryAdjustment"] = obj({"delta": {"type": "integer", "format": "int64"}, "reason": string}, ["delta", "reason"], additionalProperties=False)
schemas["InventoryMovement"] = obj({"id": uuid, "product_id": uuid, "delta": integer, "reason": string, "created_at": datetime}, ["id", "product_id", "delta", "reason", "created_at"])
schemas["OrderItemInput"] = obj({"product_id": uuid, "quantity": {"type": "integer", "format": "int64", "minimum": 1}}, ["product_id", "quantity"], additionalProperties=False)
schemas["OrderInput"] = obj({
    "customer_name": string, "customer_email": nullable_string, "customer_phone": string,
    "delivery_address": string, "payment_method": {"type": "string", "enum": ["mtn", "airtel", "cash_on_delivery"]},
    "items": array(ref("OrderItemInput")),
}, ["customer_name", "customer_phone", "delivery_address", "payment_method", "items"], additionalProperties=False)
order_props = {
    "id": uuid, "order_no": string, "customer_name": string, "customer_email": nullable_string, "customer_phone": string,
    "delivery_address": string, "payment_method": string, "status": string, "payment_status": string,
    "total_ugx": integer, "provider_reference": nullable_string,
    "provider_transaction_id": nullable_string, "created_at": datetime, "updated_at": datetime,
}
schemas["Order"] = obj(order_props, list(order_props))
schemas["OrderItem"] = obj({"product_id": uuid, "sku": string, "product_name": string, "quantity": integer, "unit_price_ugx": integer}, ["product_id", "sku", "product_name", "quantity", "unit_price_ugx"])
schemas["OrderDetail"] = obj({**order_props, "items": array(ref("OrderItem"))}, [*order_props, "items"])
payment_props = {"order_id": uuid, "order_no": string, "payment_method": string, "payment_status": string, "total_ugx": integer, "provider_reference": nullable_string, "provider_transaction_id": nullable_string, "created_at": datetime, "updated_at": datetime}
schemas["PaymentSummary"] = obj(payment_props, list(payment_props))
schemas["Image"] = obj({"id": uuid, "content_type": string, "size_bytes": integer, "url": string}, ["id", "content_type", "size_bytes", "url"])
schemas["Notification"] = obj({"id": uuid, "order_id": uuid, "channel": string, "recipient": string, "subject": string, "attempts": {"type": "integer"}, "next_attempt_at": datetime, "sent_at": {"type": "string", "format": "date-time", "nullable": True}, "cancelled_at": {"type": "string", "format": "date-time", "nullable": True}, "last_error": nullable_string}, ["id", "order_id", "channel", "recipient", "subject", "attempts", "next_attempt_at"])
document_props = {"id": uuid, "order_id": uuid, "order_no": string, "number": string, "status": {"type":"string","enum":["issued","void"]}, "notes": string, "customer_name": string, "customer_email": nullable_string, "customer_phone": string, "delivery_address": string, "payment_method": string, "payment_status": string, "total_ugx": integer, "issued_at": datetime, "updated_at": datetime}
schemas["Document"] = obj(document_props, list(document_props))
schemas["DocumentLineItem"] = obj({"sku": string, "product_name": string, "quantity": integer, "unit_price_ugx": integer}, ["sku", "product_name", "quantity", "unit_price_ugx"])
schemas["DocumentDetail"] = obj({**document_props, "items": array(ref("DocumentLineItem"))}, [*document_props, "items"])
schemas["DocumentUpdate"] = obj({"notes": string, "status": {"type":"string","enum":["issued","void"]}}, ["notes", "status"], additionalProperties=False)

gallery_kind = {"type": "string", "enum": ["installation", "product", "other"]}
nullable_date = {"type": "string", "format": "date", "nullable": True}
def text(max_length, nullable=False, min_length=None):
    value = {"type": "string", "maxLength": max_length}
    if nullable:
        value["nullable"] = True
    if min_length is not None:
        value["minLength"] = min_length
    return value
schemas["GalleryProduct"] = obj({"product_id": uuid, "quantity": {"type": "integer", "format": "int64", "minimum": 1, "maximum": 999}}, ["product_id", "quantity"])
gallery_media_props = {
    "type": {"type": "string", "enum": ["image", "video"]},
    "stage": {"type": "string", "enum": ["before", "installed", "night", "other"], "description": "At most one image each for before, installed and night"},
    "image_id": {**nullable_uuid, "description": "Required for images: an id from POST /api/v1/images"},
    "video_url": {**nullable_string, "description": "Required for videos: a YouTube link, stored as https://www.youtube.com/watch?v={id}"},
    "caption": text(120, True), "alt": text(200, True),
}
schemas["GalleryMediaInput"] = obj(gallery_media_props, ["type", "stage"])
schemas["GalleryMedia"] = obj({"id": uuid, **gallery_media_props}, ["id", *gallery_media_props])
gallery_props = {
    "slug": {"type": "string", "pattern": "^[a-z0-9]+(-[a-z0-9]+)*$", "maxLength": 80},
    "kind": gallery_kind, "title": text(120, min_length=3),
    "summary": text(300, True), "story": {**text(4000, True), "description": "Blank lines separate paragraphs"},
    "location": {**text(80, True), "description": "Town or district only"}, "system_size": text(60, True),
    "completed_on": nullable_date, "runs": {**array(text(60)), "maxItems": 12},
    "products": {**array(ref("GalleryProduct")), "maxItems": 20},
    "featured": {"type": "boolean"}, "published": {"type": "boolean"},
}
schemas["GalleryEntryInput"] = obj({**gallery_props, "media": {**array(ref("GalleryMediaInput")), "maxItems": 24}}, ["slug", "kind", "title"])
schemas["GalleryEntry"] = obj({"id": uuid, **gallery_props, "media": array(ref("GalleryMedia")), "created_at": datetime, "updated_at": datetime},
    ["id", *gallery_props, "media", "created_at", "updated_at"])

product_example = {
    "slug": "panel-450", "sku": "PANEL-450", "name": "450 W solar panel",
    "brand": "DC Power", "category": "Solar Panels & Lighting", "price": 550000,
    "stock": {"status": "out_of_stock", "quantity": 0},
    "summary": "450 W solar panel", "description": "Monocrystalline panel",
    "features": ["450 W output"], "specs": [["Power", "450 W"]], "images": [],
}
order_example = {
    "customer_name": "Amina", "customer_email": "amina@example.com",
    "customer_phone": "0772123456", "delivery_address": "Kampala",
    "payment_method": "cash_on_delivery", "items": [{"product_id": "{{productId}}", "quantity": 1}],
}

gallery_example = {
    "slug": "home-system-mukono", "kind": "installation", "title": "Home system",
    "summary": "Panels on the back roof, battery and inverter in the store room.",
    "story": "Longer text. Blank lines separate paragraphs.", "location": "Mukono",
    "system_size": "2.4 kW", "completed_on": "2026-11-20", "runs": ["8 lights", "a TV", "phone charging"],
    "products": [{"product_id": "{{productId}}", "quantity": 4}],
    "media": [
        {"type": "image", "stage": "before", "image_id": "{{imageId}}", "alt": "Bare iron-sheet roof before the work"},
        {"type": "video", "stage": "other", "video_url": "https://youtu.be/XXXXXXXXXXX", "caption": "Walk-through"},
    ],
    "featured": False, "published": True,
}

ENDPOINTS = []

def add(method, path, name, tag, response=None, status=200, body=None, example=None, auth=False,
        headers=None, query=None, description=None, binary=None, script=None, path_vars=None):
    ENDPOINTS.append(dict(method=method, path=path, name=name, tag=tag, response=response, status=status,
        body=body, example=example, auth=auth, headers=headers or [], query=query or [],
        description=description or name, binary=binary, script=script, path_vars=path_vars or {}))

add("get", "/health", "Health", "System", description="Checks PostgreSQL and Redis; returns plain text ok.")
add("get", "/openapi.json", "OpenAPI specification", "System", description="Download this OpenAPI JSON document.")
add("get", "/postman/collection.json", "Postman collection", "System", description="Download the Postman v2.1 collection; Bruno can import it too.")
add("get", "/postman/environment.json", "Postman local environment", "System", description="Download placeholder environment variables for Postman or Bruno.")
add("post", "/api/v1/admin/auth/login", "Admin login", "Authentication", "AdminLoginOutput", body="AdminLoginInput", example={"email":"{{adminEmail}}", "password":"{{adminPassword}}"}, script="if (pm.response.code === 200) pm.environment.set('adminToken', pm.response.json().data.accessToken);")
add("get", "/api/v1/admin/auth/me", "Current admin", "Authentication", "AdminUser", auth=True)
add("post", "/api/v1/admin/auth/logout", "Admin logout", "Authentication", status=204, auth=True, script="if (pm.response.code === 204) pm.environment.unset('adminToken');")
add("post", "/api/v1/auth/register", "Register customer", "Customers", "CustomerLoginOutput", 201, "CustomerRegisterInput", {"email":"{{customerEmail}}","phone":"0772123456","password":"{{customerPassword}}"}, script="if (pm.response.code === 201) pm.environment.set('customerToken', pm.response.json().data.accessToken);")
add("post", "/api/v1/auth/login", "Customer login", "Customers", "CustomerLoginOutput", body="AdminLoginInput", example={"email":"{{customerEmail}}","password":"{{customerPassword}}"}, script="if (pm.response.code === 200) pm.environment.set('customerToken', pm.response.json().data.accessToken);")
add("get", "/api/v1/auth/me", "Current customer", "Customers", "CustomerUser", auth="customer")
add("post", "/api/v1/auth/logout", "Customer logout", "Customers", status=204, auth="customer", script="if (pm.response.code === 204) pm.environment.unset('customerToken');")
add("get", "/api/v1/me/orders", "My orders", "Customers", "Order[]", auth="customer", query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("get", "/api/v1/me/orders/{id}", "My order", "Customers", "OrderDetail", auth="customer", path_vars={"id":"orderId"})
add("get", "/api/v1/products", "List products", "Products", "Product[]", query=[("category", "Filter by catalog category"), ("q", "Search name, SKU, or slug"), ("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("post", "/api/v1/products", "Create product", "Products", "Product", 201, "ProductInput", product_example, True, script="if (pm.response.code === 201) pm.environment.set('productId', pm.response.json().data.id);")
add("get", "/api/v1/products/slug/{slug}", "Get product by slug", "Products", "Product", path_vars={"slug":"productSlug"})
add("get", "/api/v1/products/{id}", "Get product by ID", "Products", "Product", path_vars={"id":"productId"})
add("put", "/api/v1/products/{id}", "Replace product", "Products", "Product", body="ProductInput", example=product_example, auth=True, path_vars={"id":"productId"})
add("delete", "/api/v1/products/{id}", "Deactivate product", "Products", status=204, auth=True, path_vars={"id":"productId"})
add("get", "/api/v1/admin/products", "List all products", "Products", "Product[]", auth=True, query=[("category", "Filter by catalog category"), ("q", "Search name, SKU, or slug"), ("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("post", "/api/v1/admin/products/{id}/inventory", "Adjust inventory", "Inventory", "InventoryMovement", 201, "InventoryAdjustment", {"delta":10,"reason":"opening stock"}, True, path_vars={"id":"productId"})
add("get", "/api/v1/admin/products/{id}/inventory", "Inventory history", "Inventory", "InventoryMovement[]", auth=True, path_vars={"id":"productId"}, query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("post", "/api/v1/images", "Upload image", "Images", "Image", 201, auth=True, binary="image/png", description="Send raw JPEG, PNG, or WebP bytes, at most 5 MiB; choose an image file in the client.", script="if (pm.response.code === 201) pm.environment.set('imageId', pm.response.json().data.id);")
add("get", "/api/v1/images/{id}", "Download image", "Images", status=200, binary="response", path_vars={"id":"imageId"})
add("get", "/api/v1/gallery", "List gallery", "Gallery", "GalleryEntry[]", query=[("kind", "installation, product or other"), ("limit", "1 to 100"), ("offset", "Nonnegative offset")], description="Published entries only: featured first, then newest completed_on.")
add("get", "/api/v1/gallery/{slug}", "Get gallery entry", "Gallery", "GalleryEntry", path_vars={"slug":"gallerySlug"}, description="404 when the entry is missing or unpublished.")
add("get", "/api/v1/admin/gallery", "List all gallery entries", "Gallery", "GalleryEntry[]", auth=True, query=[("kind", "installation, product or other"), ("limit", "1 to 100"), ("offset", "Nonnegative offset")], description="Same as List gallery, drafts included.")
add("post", "/api/v1/admin/gallery", "Create gallery entry", "Gallery", "GalleryEntry", 201, "GalleryEntryInput", gallery_example, True, description="409 for a duplicate slug; 422 for an unknown product_id or image_id, or a video_url that is not YouTube. Media ids are assigned by the server.", script="if (pm.response.code === 201) { pm.environment.set('galleryId', pm.response.json().data.id); pm.environment.set('gallerySlug', pm.response.json().data.slug); }")
add("put", "/api/v1/admin/gallery/{id}", "Replace gallery entry", "Gallery", "GalleryEntry", body="GalleryEntryInput", example=gallery_example, auth=True, path_vars={"id":"galleryId"}, description="Replaces the whole entry. Media get new ids on every write.")
add("delete", "/api/v1/admin/gallery/{id}", "Delete gallery entry", "Gallery", status=204, auth=True, path_vars={"id":"galleryId"})
add("post", "/api/v1/orders", "Create order", "Orders", "OrderDetail", 201, "OrderInput", order_example, headers=[("Idempotency-Key", "UUID identifying this checkout; reuse only for retries", "idempotencyKey")], description="Place a guest order or send a customer JWT to associate it with the signed-in account. Returns an order number and automatically issues a PDF invoice.", script="if ([200, 201].includes(pm.response.code)) { pm.environment.set('orderId', pm.response.json().data.id); pm.environment.set('orderNo', pm.response.json().data.order_no); pm.environment.set('orderKey', pm.environment.get('idempotencyKey')); }")
add("get", "/api/v1/orders/{id}", "Get customer order", "Orders", "OrderDetail", headers=[("X-Order-Key", "Checkout idempotency UUID", "orderKey")], path_vars={"id":"orderId"})
add("get", "/api/v1/admin/orders", "List orders", "Orders", "Order[]", auth=True, query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("get", "/api/v1/admin/orders/{id}", "Get admin order", "Orders", "OrderDetail", auth=True, path_vars={"id":"orderId"})
add("post", "/api/v1/admin/orders/{id}/fulfill", "Fulfill order", "Orders", "OrderDetail", auth=True, path_vars={"id":"orderId"})
add("post", "/api/v1/admin/orders/{id}/cancel", "Cancel order", "Orders", "OrderDetail", auth=True, path_vars={"id":"orderId"})
add("post", "/api/v1/orders/{id}/payment", "Pay for order", "Payments", "OrderDetail", 202, "PayInput", {"phone_number": "0772123456"}, headers=[("X-Order-Key", "Checkout idempotency UUID; or send a customer bearer token instead for an order on that account", "orderKey")], path_vars={"id":"orderId"}, description="Start an MTN or Airtel mobile money charge on the given number for a guest or customer order. Returns 202 when a charge starts and 200 when one is already in progress.")
add("get", "/api/v1/admin/payments", "List payments", "Payments", "PaymentSummary[]", auth=True, query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("get", "/api/v1/admin/payments/{id}", "Get payment order", "Payments", "Order", auth=True, path_vars={"id":"orderId"})
add("post", "/api/v1/admin/orders/{id}/payment/initiate", "Initiate mobile payment", "Payments", "Order", auth=True, path_vars={"id":"orderId"})
add("post", "/api/v1/admin/orders/{id}/payment/refresh", "Refresh payment", "Payments", "Order", auth=True, path_vars={"id":"orderId"})
add("post", "/api/v1/admin/orders/{id}/payment/cash", "Record cash payment", "Payments", "Order", auth=True, path_vars={"id":"orderId"})
add("post", "/api/v1/payments/webhooks/marzpay", "MarzPay webhook", "Payments", status=204, body="WebhookPayload", example={"data":{"transaction":{"reference":"{{providerReference}}","uuid":"{{providerTransactionId}}"}}}, headers=[("X-MarzPay-Timestamp", "Unix timestamp within five minutes", "marzpayTimestamp"), ("X-MarzPay-Signature", "v1=<hex HMAC-SHA256 of timestamp + '.' + raw body>", "marzpaySignature")], description="Provider-only callback. The signature must be computed from the exact raw request body; editing the example body invalidates a precomputed signature.")
add("get", "/api/v1/admin/notifications", "List notifications", "Notifications", "Notification[]", auth=True, query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("post", "/api/v1/admin/notifications/{id}/retry", "Retry or resend notification", "Notifications", status=204, auth=True, path_vars={"id":"notificationId"}, description="Queue an unsent notification now, or resend one that was already delivered. Cancelled orders and void documents cannot be resent. A successful response means queued; delivery happens asynchronously. Use a new Idempotency-Key for each deliberate resend.")
add("get", "/api/v1/admin/invoices", "List invoices", "Documents", "Document[]", auth=True, query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("get", "/api/v1/admin/invoices/{id}", "Get invoice", "Documents", "DocumentDetail", auth=True, path_vars={"id":"invoiceId"})
add("put", "/api/v1/admin/invoices/{id}", "Update invoice", "Documents", "DocumentDetail", body="DocumentUpdate", example={"notes":"Thank you for your order","status":"issued"}, auth=True, path_vars={"id":"invoiceId"})
add("delete", "/api/v1/admin/invoices/{id}", "Void invoice", "Documents", status=204, auth=True, path_vars={"id":"invoiceId"})
add("get", "/api/v1/admin/invoices/{id}/pdf", "Invoice PDF", "Documents", auth=True, binary="pdf", path_vars={"id":"invoiceId"})
add("post", "/api/v1/admin/orders/{order_id}/invoice", "Issue invoice", "Documents", "DocumentDetail", 201, auth=True, path_vars={"order_id":"orderId"}, script="if ([200, 201].includes(pm.response.code)) pm.environment.set('invoiceId', pm.response.json().data.id);")
add("get", "/api/v1/admin/receipts", "List receipts", "Documents", "Document[]", auth=True, query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("get", "/api/v1/admin/receipts/{id}", "Get receipt", "Documents", "DocumentDetail", auth=True, path_vars={"id":"receiptId"})
add("put", "/api/v1/admin/receipts/{id}", "Update receipt", "Documents", "DocumentDetail", body="DocumentUpdate", example={"notes":"Payment received","status":"issued"}, auth=True, path_vars={"id":"receiptId"})
add("delete", "/api/v1/admin/receipts/{id}", "Void receipt", "Documents", status=204, auth=True, path_vars={"id":"receiptId"})
add("get", "/api/v1/admin/receipts/{id}/pdf", "Receipt PDF", "Documents", auth=True, binary="pdf", path_vars={"id":"receiptId"})
add("post", "/api/v1/admin/orders/{order_id}/receipt", "Issue receipt", "Documents", "DocumentDetail", 201, auth=True, path_vars={"order_id":"orderId"}, script="if ([200, 201].includes(pm.response.code)) pm.environment.set('receiptId', pm.response.json().data.id);")
add("get", "/api/v1/documents/{kind}/{id}/pdf", "Signed document PDF", "Documents", binary="pdf", path_vars={"kind":"documentKind", "id":"documentId"}, query=[("token", "Signed document access token")], description="Download an issued PDF using the signed link sent by SMS or email.")
add("get", "/api/v1/me/invoices", "My invoices", "Customers", "Document[]", auth="customer", query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("get", "/api/v1/me/invoices/{id}", "My invoice", "Customers", "DocumentDetail", auth="customer", path_vars={"id":"invoiceId"})
add("get", "/api/v1/me/invoices/{id}/pdf", "My invoice PDF", "Customers", auth="customer", binary="pdf", path_vars={"id":"invoiceId"})
add("get", "/api/v1/me/receipts", "My receipts", "Customers", "Document[]", auth="customer", query=[("limit", "1 to 100"), ("offset", "Nonnegative offset")])
add("get", "/api/v1/me/receipts/{id}", "My receipt", "Customers", "DocumentDetail", auth="customer", path_vars={"id":"receiptId"})
add("get", "/api/v1/me/receipts/{id}/pdf", "My receipt PDF", "Customers", auth="customer", binary="pdf", path_vars={"id":"receiptId"})
add("get", "/s/{code}", "Open short document link", "Documents", status=307, path_vars={"code": "shortCode"}, description="Redirect to the signed PDF URL associated with a notification link.")

schemas["PayInput"] = obj({"phone_number": string}, ["phone_number"])
schemas["WebhookPayload"] = obj({"data": obj({"transaction": obj({"reference": string, "uuid": uuid}, ["reference", "uuid"])}, ["transaction"])}, ["data"])


def response_schema(name):
    if name is None:
        return None
    if name.endswith("[]"):
        return obj({"data": array(ref(name[:-2])), "pagination": ref("Pagination")}, ["data", "pagination"])
    return obj({"data": ref(name)}, ["data"])


def spec_parameter(name, location, description, required=False):
    value = {"name": name, "in": location, "description": description, "required": required, "schema": string}
    if name in ("limit", "offset"):
        value["schema"] = {"type": "integer", "minimum": 1 if name == "limit" else 0}
        if name == "limit":
            value["schema"]["maximum"] = 100
    if name in ("id", "order_id"):
        value["schema"] = uuid
    if name == "token":
        value["required"] = True
    if name == "kind" and location == "query":
        value["schema"] = gallery_kind
    return value


paths = {}
for endpoint in ENDPOINTS:
    method, path = endpoint["method"], endpoint["path"]
    operation = {"tags": [endpoint["tag"]], "summary": endpoint["name"], "description": endpoint["description"], "operationId": method + "_" + path.strip("/").replace("/", "_").replace("{", "").replace("}", "").replace("-", "_"), "responses": {}}
    parameters = []
    for name in endpoint["path_vars"]:
        parameters.append(spec_parameter(name, "path", f"{name} path value", True))
    for name, description in endpoint["query"]:
        parameters.append(spec_parameter(name, "query", description))
    for name, description, _ in endpoint["headers"]:
        parameters.append(spec_parameter(name, "header", description, True))
    if parameters:
        operation["parameters"] = parameters
    if endpoint["auth"]:
        operation["security"] = [{"customerBearer": []}] if endpoint["auth"] == "customer" else [{"adminBearer": []}]
    if endpoint["auth"] is True and method in ("post", "put", "delete", "patch"):
        parameters.append(spec_parameter("Idempotency-Key", "header", "Optional UUID for retry-safe admin writes"))
    if endpoint["body"]:
        operation["requestBody"] = {"required": True, "content": {"application/json": {"schema": ref(endpoint["body"]), "example": endpoint["example"]}}}
    if endpoint["binary"] == "image/png":
        operation["requestBody"] = {"required": True, "description": "Raw image bytes, maximum 5 MiB", "content": {media: {"schema": {"type": "string", "format": "binary"}} for media in ("image/jpeg", "image/png", "image/webp")}}
    status = str(endpoint["status"])
    success = {"description": "Success" if status != "204" else "No content"}
    if endpoint["response"]:
        success["content"] = {"application/json": {"schema": response_schema(endpoint["response"])}}
    elif endpoint["binary"] == "response":
        success["content"] = {media: {"schema": {"type": "string", "format": "binary"}} for media in ("image/jpeg", "image/png", "image/webp")}
    elif endpoint["binary"] == "pdf":
        success["content"] = {"application/pdf": {"schema": {"type": "string", "format": "binary"}}}
    elif path == "/health":
        success["content"] = {"text/plain": {"schema": string, "example": "ok"}}
    elif path.endswith(".json"):
        success["content"] = {"application/json": {"schema": {"type": "object"}}}
    operation["responses"][status] = success
    operation["responses"]["default"] = {"description": "Error", "content": {"application/json": {"schema": ref("Error")}}}
    paths.setdefault(path, {})[method] = operation

router_paths = set()
for source in [*sorted((ROOT / "src").glob("*/routes.rs")), ROOT / "src/openapi.rs"]:
    prefix = "" if source.parent.name in ("health", "shortner") or source.name == "openapi.rs" else "/api/v1"
    router_paths.update(prefix + path for path in re.findall(r'\.route\(\s*"([^"]+)"', source.read_text()))
if router_paths != set(paths):
    missing = sorted(router_paths - set(paths))
    stale = sorted(set(paths) - router_paths)
    raise SystemExit(f"OpenAPI/router path mismatch: missing={missing}, stale={stale}")

spec = {
    "openapi": "3.0.3",
    "info": {"title": "DC Power Shop API", "version": "0.2.0", "description": "Solar catalog, installation gallery, inventory, customer and guest orders, payments, PDF invoices and receipts, and JWT authentication. Create an admin with `make admin-create EMAIL=you@example.com`. All money values are integer UGX. JSON success responses use data; paginated lists also include pagination. Errors use error.code and error.message."},
    "servers": [{"url": "http://127.0.0.1:5000", "description": "Local API"}],
    "tags": [{"name": tag} for tag in ("System", "Authentication", "Customers", "Products", "Inventory", "Images", "Gallery", "Orders", "Payments", "Notifications", "Documents")],
    "paths": paths,
    "components": {"securitySchemes": {"adminBearer": {"type": "http", "scheme": "bearer", "bearerFormat": "JWT"}, "customerBearer": {"type": "http", "scheme": "bearer", "bearerFormat": "JWT"}}, "schemas": schemas},
}

collection_items = []
for sequence, endpoint in enumerate(ENDPOINTS, 1):
    path = endpoint["path"]
    for key, variable in endpoint["path_vars"].items():
        path = path.replace("{" + key + "}", "{{" + variable + "}}")
    request = {"method": endpoint["method"].upper(), "header": [], "url": "{{baseUrl}}" + path, "description": endpoint["description"]}
    if endpoint["auth"]:
        token_variable = "customerToken" if endpoint["auth"] == "customer" else "adminToken"
        request["auth"] = {"type": "bearer", "bearer": [{"key": "token", "value": "{{" + token_variable + "}}", "type": "string"}]}
        if endpoint["auth"] is True and endpoint["method"] in ("post", "put", "delete", "patch"):
            request["header"].append({"key": "Idempotency-Key", "value": "{{adminIdempotencyKey}}", "type": "text", "disabled": True})
    else:
        request["auth"] = {"type": "noauth"}
    if endpoint["query"] and any(name == "token" for name, _ in endpoint["query"]):
        request["url"] += "?token={{documentToken}}"
    for name, _, variable in endpoint["headers"]:
        request["header"].append({"key": name, "value": "{{" + variable + "}}", "type": "text"})
    if endpoint["body"]:
        request["header"].append({"key": "Content-Type", "value": "application/json", "type": "text"})
        request["body"] = {"mode": "raw", "raw": json.dumps(endpoint["example"], indent=2)}
    if endpoint["binary"] == "image/png":
        request["header"].append({"key": "Content-Type", "value": "image/png", "type": "text"})
        request["body"] = {"mode": "file", "file": {"src": ""}}
    item = {"name": endpoint["name"], "request": request, "response": []}
    if endpoint["script"]:
        item["event"] = [{"listen": "test", "script": {"type": "text/javascript", "exec": endpoint["script"].splitlines()}}]
    tag_folder = next((folder for folder in collection_items if folder["name"] == endpoint["tag"]), None)
    if tag_folder is None:
        tag_folder = {"name": endpoint["tag"], "item": []}
        collection_items.append(tag_folder)
    tag_folder["item"].append(item)

collection = {"info": {"name": "DC Power Shop API", "_postman_id": "50f6d05e-96e6-4661-b31b-d93e0774f982", "description": "Import with the Local environment. Create an admin with the CLI, enter admin credentials, then run Admin login. Customers can self-register. Request scripts save JWTs and created IDs. Set a fresh UUID for each new checkout or admin write that uses an Idempotency-Key.", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"}, "item": collection_items}

variables = {
    "baseUrl": "http://127.0.0.1:5000",
    "adminEmail": "you@example.com", "adminPassword": "", "adminToken": "",
    "customerEmail": "customer@example.com", "customerPassword": "", "customerToken": "",
    "adminIdempotencyKey": "",
    "productId": "00000000-0000-4000-8000-000000000001", "productSlug": "panel-450",
    "orderId": "00000000-0000-4000-8000-000000000002", "orderKey": "",
    "orderNo": "", "invoiceId": "00000000-0000-4000-8000-000000000006", "receiptId": "00000000-0000-4000-8000-000000000007",
    "documentKind": "invoice", "documentId": "00000000-0000-4000-8000-000000000006", "documentToken": "",
    "shortCode": "",
    "idempotencyKey": "8b72da9c-d751-4459-b5ed-c752dc4d4cb5",
    "imageId": "00000000-0000-4000-8000-000000000003",
    "notificationId": "00000000-0000-4000-8000-000000000004",
    "galleryId": "00000000-0000-4000-8000-000000000008", "gallerySlug": "home-system-mukono",
    "marzpayTimestamp": "", "marzpaySignature": "",
    "providerReference": "", "providerTransactionId": "00000000-0000-4000-8000-000000000005",
}
environment = {"id": "3d1b7059-3b9c-43e2-96fa-f2f4e2131e1e", "name": "DC Power Local", "values": [{"key": key, "value": value, "enabled": True, "type": "default"} for key, value in variables.items()], "_postman_variable_scope": "environment", "_postman_exported_using": "DC Power API artifact generator"}

for path, value in ((ROOT / "openapi.json", spec), (OUT / "dc-power.postman_collection.json", collection), (OUT / "dc-power.local.postman_environment.json", environment)):
    content = json.dumps(value, ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv:
        if not path.exists() or path.read_text() != content:
            raise SystemExit(f"Outdated API artifact: {path}. Run make api-artifacts")
    else:
        path.write_text(content)
