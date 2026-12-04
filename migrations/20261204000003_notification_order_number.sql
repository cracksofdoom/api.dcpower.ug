-- Replace the old UUID in queued order confirmation messages with the customer-facing order number.
UPDATE notification_outbox AS notification
SET body = replace(notification.body, notification.order_id::text, orders.order_no)
FROM orders
WHERE notification.order_id = orders.id
  AND notification.sent_at IS NULL
  AND notification.body LIKE 'DC Power: Order received for order ' || notification.order_id::text || '.%';
