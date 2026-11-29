# Deployment Troubleshooting

## Purpose

Diagnose common deployment failures fast.

## Scope

Build and runtime failures on Vercel/Render/Supabase.

## Matrix

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| Rust build OOM / timeout | building whole workspace | `cargo build -p <service>`; enable sccache |
| `error: no bin target` | wrong Dockerfile path | check `dockerfilePath` and context |
| Service starts then exits | missing required env | read the fail-fast log line naming the variable |
| `prepared statement does not exist` | pooled connection without `statement_cache_size=0` | add the parameter |
| `too many connections` | direct connections from all services | use the pooler URL for runtime |
| Health check failing, app fine | migrations behind | run migrations with `DATABASE_DIRECT_URL` |
| Advisory lock never acquired | lock executed through the pooler | use the direct URL |
| Orchestrator idle | Redis unreachable or leadership not acquired | check logs for "relay leader" |
| Window never closes | closer not running / clock skew | check `window_close_lag_seconds` |
| 401 on every API call | Clerk issuer mismatch | compare `CLERK_ISSUER` with the token `iss` |
| Redirect loop after sign-in | Clerk redirect URL not allowlisted | add exact production URL |
| Blank frontend page | SPA rewrite missing | add `/(.*) → /index.html` |
| `VITE_API_BASE_URL` undefined | variable added after build | redeploy |
| Webhook 404 | GitHub App URL mismatch | update the App's webhook URL |
| Webhook 401 | secret mismatch | rotate and update both sides |
| Emails not delivered | domain not verified in Resend | verify DNS records |
| Images larger than expected | debug build or missing strip | check build profile |

## First-response commands

```bash
curl -s https://api.releasemind.app/health/ready | jq
curl -s https://api.releasemind.app/api/v1/system-status | jq
# Render: check the deploy log for the first error, not the last
```

## Escalation

If health is green but behaviour is wrong, treat it as a product bug, not a deployment issue: capture the request id and check traces.

## Acceptance criteria

- Each symptom above maps to a verified cause/fix (updated as encountered).
- No fix requires guessing a secret value.

## Related documents

- [failure-runbooks](../14-operations/failure-runbooks.md)
- [render-health-checks](render-health-checks.md)
