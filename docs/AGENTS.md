# AGENTS.md — ReleaseMind documentation rules

## Purpose

Canonical operating rules for any agent (human or AI) working in the ReleaseMind documentation
corpus. This file lives inside `docs/` so it travels with the repository; the same rules are
mirrored in `~/.kiro/steering/AGENTS.md` for automatic loading in Kiro.

## Scope

Applies to every file under `docs/`. It does not authorise code, migrations, deployments or
provider-side changes — see `15-implementation/milestone-plan.md` (M0) for those.

## 1. What this repository is

ReleaseMind is a release intelligence and progressive delivery platform. **This repository is the
specification, not the implementation.**

- `docs/` — 314 Markdown documents: product, architecture, backend, frontend, API, database,
  integrations, release domain, observability, security, testing, deployment, AI agents,
  operations, implementation plan, 20 ADRs.
- `.kiro/` — agent configuration (skills, steering). Not product content.
- There is **no application code, no migrations, no CI config, no git history, and no provider
  account**. `README.md` states this: "Status: specification".

Your job here is to produce and repair documentation that another team can implement without
making new architectural decisions.

## 2. Hard boundaries

1. **Touch `docs/` only** unless the owner explicitly asks for something else.
2. **Never create root-level files** (`README.md`, `AGENTS.md`, `CLAUDE.md`, `.env.example` at the
   repository root). Root instruction files for this project live in `~/.kiro/steering/` by the
   owner's choice.
3. **Never write application code, migrations, SQL files, configs, package manifests or CI
   workflows.** If asked to "start building", do not improvise: say the repository is
   specification-only and point to `15-implementation/milestone-plan.md` (M0).
4. **Never run** deployments, migrations, database imports, provider API calls that create or mutate
   resources, or anything against a real environment.
5. **Never invent** provider endpoints, request/response fields, rate limits, prices or plan
   allowances. Cite the provider's own documentation, or mark the claim `UNVERIFIED` with the docs
   link and a `Verified: YYYY-MM-DD` date. Current verification date in the corpus: `2026-11-28`.
6. **Never put a secret value** anywhere — placeholders only, in the form `<placeholder>`. Credential
   *names* belong in the two sanctioned tables (see §8).
7. **No mass refactors** of untouched files, no renames, no reordering for taste. Make the smallest
   set of edits that satisfies the request.

## 3. Where the truth lives

| Question | Authoritative file |
| --- | --- |
| How documents must be written | `00-governance/documentation-standards.md` |
| What every term means / canonical spellings | `00-governance/project-terminology.md` |
| Every file and its purpose | `00-governance/documentation-index.md` |
| Why the architecture is what it is | `adr/README.md` + `adr/adr-001…020` |
| Which service owns which route/table | `02-architecture/service-boundaries.md` |
| Complete route catalogue | `05-api/api-overview.md` |
| Tables, columns, indexes, RLS | `06-database/*` |
| Release transitions and preconditions | `08-release-management/release-state-machine.md` |
| Metric formulas and worked examples | `09-observability/metric-calculation.md` |
| Required test scenarios S1–S20, invariants RS-01…RS-12 | `11-testing/testing-strategy.md`, `11-testing/rollout-safety-testing.md` |
| Backend env vars | `12-deployment/render-environment-variables.md` |
| Frontend env vars | `12-deployment/vercel-environment-variables.md` |
| Alerts and runbook anchors | `14-operations/failure-runbooks.md` |
| Undecided / decided questions Q-01…Q-10 | `15-implementation/open-questions.md` |
| Accepted shortcuts | `15-implementation/technical-debt-register.md` |

When a document contradicts one of these, the authoritative file wins and the other document is the
defect to fix.

## 4. Mandatory document shape

Every functional document contains, in this order:

1. `# Title`
2. `## Purpose` — one paragraph: why the file exists.
3. `## Scope` — what it covers and explicitly what it excludes.
4. `## Architectural context` — links to governing ADRs/principles, only where relevant.
5. Body — the specification.
6. `## Dependencies` — what must exist first.
7. `## Security considerations` — where the subject touches data, auth, secrets or external systems.
8. `## Testing considerations` — how the specification is verified.
9. `## Acceptance criteria` — falsifiable bullets.
10. `## Related documents` — relative links.

ADRs use the template in `00-governance/architecture-decision-process.md` instead. Small governance
or index documents may omit sections 6–8, but must never omit Purpose, Scope, Acceptance criteria
and Related documents.

Writing rules: concrete over aspirational; RFC 2119 keywords (`MUST`, `MUST NOT`, `SHOULD`, `MAY`);
tables over prose for states, error codes, permissions and thresholds; Mermaid diagrams only inside
fenced `mermaid` blocks with default settings; language-tagged code fences; roughly 1,800 words per
file before splitting.

## 5. Identifiers and demo data are canonical

Reuse these exact values; never re-invent names, numbers or thresholds in a new document:

| Item | Canonical value |
| --- | --- |
| Organisation / project | `PayFlow` / `proj_payflow` |
| Release | `Payment Engine V2` (`rel_payments_v2_001`) |
| Feature / segment | `release_payment_v2` / `payment_v2_canary` |
| Rollout stages | 1 → 5 → 10 → 25 → 50 → 100 % |
| Healthy window | 99.2 % success, 0.8 % failure, P95 280 ms, 1 000 samples |
| Regression window | 2.4 % failure, P95 620 ms |
| Thresholds | `max_payment_failure_rate` 1.5, `max_error_rate` 2.0, `max_p95_latency_ms` 500, `minimum_sample_count` 100 |
| Window length | 300 s; `auto_advance=false`; approval TTL 86 400 s |
| Percentile method | nearest-rank; `unknown` is a first-class result |

Changing any of these requires updating every document that quotes them, in the same change.

## 6. Invariants that must never be documented away

- One active stage per release; one open (non-terminal) release per project.
- No stage advance without a fresh `pass` decision **and** a verified provider read-back.
- Every transition writes its audit record and its transactional-outbox row in the same transaction.
- Every tenant-scoped query carries `organization_id`; cross-tenant access returns 404, not 403.
- Missing or stale telemetry is `unknown` — never `healthy`, never coerced to zero.
- Synthetic or demo traffic is refused in production decisions.
- Thresholds cannot be loosened after a release starts.
- Rollback targets a previously verified stage only.
- PostgreSQL is the durable source of truth; Redis is cache, rate limiting and short-lived
  coordination only; the job queue is the Postgres outbox, not Redis.
- Flagsmith owns feature state and targeting; ReleaseMind never ships flag evaluation as a product
  feature; AI never authorises a rollout.

## 7. Links, index and counts

- All links are relative, end in `.md`, and resolve from the file's own directory. The only directory
  link allowed is `adr/README.md`.
- Anchors are lower-case hyphenated headings.
- **A new file is not done until it is listed in `00-governance/documentation-index.md`**, in the
  right section, with its H1 title, and the footer count is updated.
- `README.md` section table is updated when a section gains its first file.

## 8. Environment variables

Exactly two tables are sanctioned, and they are the only place variable names may be enumerated:

- `12-deployment/render-environment-variables.md` (backend)
- `12-deployment/vercel-environment-variables.md` (frontend)

Adding a variable requires editing the owning table in the same change. No variable values, ever.
`VITE_`-prefixed variables are public by definition and must never carry a secret. Supabase
`anon`/`service_role` keys, Upstash REST tokens and any `.env.example` at the repo root are out of
scope by decision.

## 9. Verification gate (run before you report success)

From the repository root:

```bash
find docs -name '*.md' | wc -l          # expected total, currently 314
python - docs <<'PY'
import os,re
bad=[]
for dp,_,fs in os.walk("docs"):
    for f in fs:
        if f.endswith(".md"):
            p=os.path.join(dp,f)
            for m in re.finditer(r"\]\(([^)\s]+)\)", open(p,encoding="utf-8").read()):
                t=m.group(1).split("#")[0]
                if t and not t.startswith(("http","mailto")) \
                   and not os.path.exists(os.path.normpath(os.path.join(dp,t))):
                    bad.append((p,t))
print("broken:",len(bad));[print(" ",b) for b in bad]
PY
```

Both must be clean before you claim the change is complete. Report the numbers you actually saw;
never claim a check you did not run. There is no build, test or lint step in this repository — the
link check and the section structure are the whole gate.

## 10. Change protocol

| Situation | Required artefact |
| --- | --- |
| A new architectural decision | Next free ADR number, full ADR file, row added to `adr/README.md` |
| A decision reversed | Status `superseded` on the old ADR, new ADR that supersedes it |
| Something unverified | `UNVERIFIED` marker + provider docs link + `Verified:` date, and a `Q-nn` entry in `15-implementation/open-questions.md` |
| A shortcut accepted | Row in `15-implementation/technical-debt-register.md` with trigger for repayment |
| Scope or milestone change | `01-product/product-scope.md` and `15-implementation/milestone-plan.md` together |
| New risk | `15-implementation/risk-register.md` |

Do not answer an open question by silently choosing in a document; record the choice where the
project records choices.

## 11. Definition of done for a documentation task

- [ ] The request is satisfied literally; nothing extra was added "for polish".
- [ ] Only `docs/` changed (unless the owner asked otherwise).
- [ ] New/edited files follow the §4 shape and §5 identifiers.
- [ ] Cross-references added in both directions where a sibling document should point back.
- [ ] `documentation-index.md` and any affected counts updated.
- [ ] Link check clean; file count reported.
- [ ] Provider claims cited or `UNVERIFIED`; no invented endpoint, limit or price.
- [ ] No secret, real key or credential value anywhere.
- [ ] The final message states what was checked and what was not.

## 12. Workflow for larger requests

1. Read `00-governance/documentation-standards.md` and the authoritative file from §3 for the
   topic — do not write from memory.
2. Search first: search for the identifier or claim across `docs/` to find every place that
   already states it.
3. Edit all affected files in one pass so the corpus never temporarily contradicts itself.
4. Regenerate/repair the index, run the gate, then report.

## Dependencies

`00-governance/documentation-standards.md`, `00-governance/source-of-truth-policy.md`.

## Security considerations

This file contains rules only; no secrets, no provider endpoints, no credentials.

## Testing considerations

The gate in §9 is the verification for any change made under these rules.

## Acceptance criteria

- Every functional document in `docs/` follows §4.
- The link check in §9 reports zero broken links.
- The file count reported matches `find docs -name '*.md' | wc -l`.

## Related documents

- `00-governance/documentation-standards.md`
- `00-governance/documentation-index.md`
- `00-governance/source-of-truth-policy.md`
- `CLAUDE.md`
