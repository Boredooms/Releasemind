-- Outbox relay functions (cross-tenant by design, SECURITY DEFINER, executable only by the app role)
-- and the `completed` stage status needed when a later stage supersedes an earlier active one.

ALTER TABLE rollout_stages DROP CONSTRAINT rollout_stages_status_check;
ALTER TABLE rollout_stages ADD CONSTRAINT rollout_stages_status_check CHECK (status IN
  ('pending','proposed','awaiting_approval','authorized','applying','active','paused',
   'rolled_back','failed','skipped','completed'));

CREATE OR REPLACE FUNCTION outbox_claim(p_limit integer, p_worker text, p_lease_seconds integer)
RETURNS TABLE (id uuid, event_type text, organization_id uuid, aggregate_type text, aggregate_id uuid,
               payload jsonb, correlation_id uuid, attempts smallint)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  WITH claimable AS (
    SELECT o.id FROM outbox_events o
    WHERE o.dispatched_at IS NULL AND o.available_at <= now()
      AND (o.claimed_until IS NULL OR o.claimed_until < now())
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

CREATE OR REPLACE FUNCTION outbox_complete(p_id uuid) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  UPDATE outbox_events SET dispatched_at = now(), claimed_by = NULL, claimed_until = NULL, last_error = NULL WHERE id = p_id
$$;

-- Retry later, or move to the dead-letter table once attempts reach the cap.
CREATE OR REPLACE FUNCTION outbox_fail(p_id uuid, p_error text, p_max_attempts integer, p_retry_seconds integer)
RETURNS text
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public AS $$
DECLARE ev outbox_events%ROWTYPE;
BEGIN
  SELECT * INTO ev FROM outbox_events WHERE id = p_id FOR UPDATE;
  IF NOT FOUND THEN RETURN 'missing'; END IF;
  IF ev.attempts >= p_max_attempts THEN
    INSERT INTO outbox_dead_letters (id, original_event_id, event_type, organization_id, payload, attempts, last_error)
    VALUES (gen_random_uuid(), ev.id, ev.event_type, ev.organization_id, ev.payload, ev.attempts, left(p_error, 2000));
    UPDATE outbox_events SET dispatched_at = now(), last_error = left(p_error, 2000), claimed_by = NULL, claimed_until = NULL WHERE id = p_id;
    RETURN 'dead_lettered';
  END IF;
  UPDATE outbox_events
  SET available_at = now() + make_interval(secs => p_retry_seconds), last_error = left(p_error, 2000),
      claimed_by = NULL, claimed_until = NULL
  WHERE id = p_id;
  RETURN 'retry';
END $$;

REVOKE ALL ON FUNCTION outbox_claim(integer, text, integer) FROM PUBLIC;
REVOKE ALL ON FUNCTION outbox_complete(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION outbox_fail(uuid, text, integer, integer) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION outbox_claim(integer, text, integer) TO releasemind_app;
GRANT EXECUTE ON FUNCTION outbox_complete(uuid) TO releasemind_app;
GRANT EXECUTE ON FUNCTION outbox_fail(uuid, text, integer, integer) TO releasemind_app;
