CREATE TABLE customers (
    id UUID PRIMARY KEY,
    email TEXT NOT NULL UNIQUE CHECK (email = lower(email)),
    phone TEXT,
    password_hash TEXT NOT NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE SEQUENCE order_number_seq;
ALTER TABLE orders ADD COLUMN order_no TEXT;
UPDATE orders SET order_no = 'ORD-' || to_char(created_at AT TIME ZONE 'Africa/Kampala', 'YYYY') || '-' || lpad(nextval('order_number_seq')::text, 8, '0');
ALTER TABLE orders ALTER COLUMN order_no SET NOT NULL;
ALTER TABLE orders ADD CONSTRAINT orders_order_no_unique UNIQUE (order_no);
ALTER TABLE orders ADD COLUMN customer_id UUID REFERENCES customers(id);
CREATE INDEX orders_customer_created ON orders(customer_id, created_at DESC, id DESC) WHERE customer_id IS NOT NULL;

CREATE SEQUENCE invoice_number_seq;
CREATE TABLE invoices (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL UNIQUE REFERENCES orders(id),
    number TEXT NOT NULL UNIQUE,
    status TEXT NOT NULL DEFAULT 'issued' CHECK (status IN ('issued', 'void')),
    notes TEXT NOT NULL DEFAULT '',
    issued_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX invoices_issued ON invoices(issued_at DESC, id DESC);

CREATE SEQUENCE receipt_number_seq;
CREATE TABLE receipts (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL UNIQUE REFERENCES orders(id),
    number TEXT NOT NULL UNIQUE,
    status TEXT NOT NULL DEFAULT 'issued' CHECK (status IN ('issued', 'void')),
    notes TEXT NOT NULL DEFAULT '',
    issued_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX receipts_issued ON receipts(issued_at DESC, id DESC);

ALTER TABLE notification_outbox ADD COLUMN invoice_id UUID REFERENCES invoices(id);
ALTER TABLE notification_outbox ADD COLUMN receipt_id UUID REFERENCES receipts(id);
ALTER TABLE notification_outbox ADD CONSTRAINT notification_one_document CHECK (invoice_id IS NULL OR receipt_id IS NULL);
