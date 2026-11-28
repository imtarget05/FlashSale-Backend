-- Export only status and counts. A single SELECT uses one PostgreSQL snapshot.
SELECT payment.status,
       COUNT(created.id),
       COUNT(refunded.id)
FROM payment_records AS payment
LEFT JOIN payment_outbox AS created
       ON created.idempotency_key = payment.idempotency_key
      AND created.routing_key = 'payment.completed'
LEFT JOIN payment_outbox AS refunded
       ON refunded.idempotency_key = payment.idempotency_key || ':refund'
      AND refunded.routing_key = 'payment.refunded'
WHERE payment.status IN ('Succeeded', 'Refunded')
GROUP BY payment.idempotency_key, payment.status
ORDER BY payment.idempotency_key;
