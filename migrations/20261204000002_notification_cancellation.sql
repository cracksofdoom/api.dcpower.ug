ALTER TABLE notification_outbox ADD COLUMN IF NOT EXISTS cancelled_at TIMESTAMPTZ;
