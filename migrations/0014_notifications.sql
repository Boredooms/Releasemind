-- Approval email delivery tracking and per-consumer outbox claims.
--
-- notification_attempts gains the provider delivery state (Resend `last_event`), how many sends were tried,
-- and a masked recipient hint for display. The plain address is never stored; recipient_hash identifies it.
ALTER TABLE notification_attempts
  ADD COLUMN attempts            smallint NOT NULL DEFAULT 1,
  ADD COLUMN recipient_hint      text,
  ADD COLUMN delivery_status     text,
  ADD COLUMN delivery_checked_at timestamptz,
  ADD COLUMN updated_at          timestamptz NOT NULL DEFAULT now();
CREATE INDEX idx_notification_attempts_tracking ON notification_attempts (attempted_at)
  WHERE status = 'sent' AND provider_id IS NOT NULL;

-- Same contract as outbox_claim, restricted by event type, so the notifier and the orchestrator never take
-- each other's events. NULL include means "any"; NULL exclude means "none".
CREATE OR REPLACE FUNCTION outbox_claim_filtered(p_limit integer, p_worker text, p_lease_seconds integer,
                                                 p_include text[], p_exclude text[])
RETURNS TABLE (id uuid, event_type text, organization_id uuid, aggregate_type text, aggregate_id uuid,
               payload jsonb, correlation_id uuid, attempts smallint)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  WITH claimable AS (
    SELECT o.id FROM outbox_events o
    WHERE o.dispatched_at IS NULL AND o.available_at <= now()
      AND (o.claimed_until IS NULL OR o.claimed_until < now())
      AND (p_include IS NULL OR o.event_type = ANY (p_include))
      AND (p_exclude IS NULL OR NOT (o.event_type = ANY (p_exclude)))
    ORDER BY o.available_at, o.id
    LIMIT GREATEST(p_limit, 1)
    FOR UPDATE SKIP LOCKED
  )
  UPDATE outbox_events e
  SET claimed_by = p_worker,
      claimed_until = now() + make_interval(secs => p_lease_seconds),
      attempts = e.attempts + 1
  FROM claimable c
  WHERE e.id = c.id
  RETURNING e.id, e.event_type, e.organization_id, e.aggregate_type, e.aggregate_id, e.payload, e.correlation_id, e.attempts
$$;

-- Sent emails whose delivery outcome is not final yet, across tenants, for the delivery poller.
CREATE OR REPLACE FUNCTION notifications_awaiting_delivery(p_limit integer)
RETURNS TABLE (id uuid, organization_id uuid, provider_id text)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT n.id, n.organization_id, n.provider_id FROM notification_attempts n
  WHERE n.status = 'sent' AND n.provider_id IS NOT NULL
    AND (n.delivery_status IS NULL OR n.delivery_status IN ('sent','queued','scheduled','delivery_delayed'))
    AND n.attempted_at > now() - interval '24 hours'
    AND (n.delivery_checked_at IS NULL OR n.delivery_checked_at < now() - interval '30 seconds')
  ORDER BY n.attempted_at
  LIMIT GREATEST(p_limit, 1)
$$;

REVOKE ALL ON FUNCTION outbox_claim_filtered(integer, text, integer, text[], text[]) FROM PUBLIC;
REVOKE ALL ON FUNCTION notifications_awaiting_delivery(integer) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION outbox_claim_filtered(integer, text, integer, text[], text[]) TO releasemind_app;
GRANT EXECUTE ON FUNCTION notifications_awaiting_delivery(integer) TO releasemind_app;
