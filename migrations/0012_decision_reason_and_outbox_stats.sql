-- Decision reason (why a result is what it is) and cross-tenant outbox statistics for the health endpoint.
ALTER TABLE release_decisions ADD COLUMN reason text;

CREATE OR REPLACE FUNCTION outbox_stats()
RETURNS TABLE (pending bigint, oldest_pending_seconds double precision, dead_letters bigint)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT
    (SELECT count(*) FROM outbox_events WHERE dispatched_at IS NULL),
    (SELECT EXTRACT(EPOCH FROM (now() - min(created_at))) FROM outbox_events WHERE dispatched_at IS NULL AND available_at <= now()),
    (SELECT count(*) FROM outbox_dead_letters WHERE replayed_at IS NULL)
$$;
REVOKE ALL ON FUNCTION outbox_stats() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION outbox_stats() TO releasemind_app;