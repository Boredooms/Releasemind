# Documentation Standards

## Purpose

Define the mandatory structure, tone and evidence rules for every document in this repository so that the corpus stays consistent, reviewable and machine-consumable by coding agents.

## Scope

Applies to all files under `docs/` and to root instruction files that reference them.

## Architectural context

Documentation is a build artefact of the platform, not a marketing surface. An agent must be able to read a document and produce code without asking architectural questions. See [architecture-decision-process](architecture-decision-process.md) and [source-of-truth-policy](source-of-truth-policy.md).

## Document shape

Every functional document contains, in order:

1. `# Title`
2. `## Purpose` — one paragraph, why the document exists.
3. `## Scope` — what it covers and explicitly excludes.
4. `## Architectural context` — links to the governing ADRs and principles (only where relevant).
5. Body — the specification itself.
6. `## Dependencies` — documents and services that must exist first.
7. `## Security considerations` — where the subject touches data, auth, secrets or external systems.
8. `## Testing considerations` — how the specification is verified.
9. `## Acceptance criteria` — checkable bullet list.
10. `## Related documents` — relative links.

Short ADRs use the ADR template in [architecture-decision-process](architecture-decision-process.md) instead.

## Writing rules

- **Concrete over aspirational.** Never write "implement security". Write the control, its location and its failure mode.
- **No invented provider behaviour.** Provider endpoints, limits and prices are cited or marked `UNVERIFIED` with a documentation link. See [integrations-overview](../07-integrations/integrations-overview.md).
- **No secrets.** Placeholders only, in the form `<placeholder>`.
- **Deterministic wording.** Use `MUST`, `MUST NOT`, `SHOULD`, `MAY` with their RFC 2119 meaning.
- **Identifiers are canonical.** Table names, headers, env vars and event names use the exact spelling defined in [project-terminology](project-terminology.md) and the API/database documents.
- **Diagrams are Mermaid** inside fenced `mermaid` blocks and MUST render with default Mermaid settings (no HTML labels).
- **Tables over prose** for enumerations: states, error codes, permissions, thresholds.
- **One topic per file.** If a document exceeds roughly 1,800 words, split it and index both parts.

## Metadata conventions

| Field | Rule |
| --- | --- |
| Verification date | Any provider claim that can change carries `Verified: YYYY-MM-DD` |
| Status | `draft`, `proposed`, `accepted`, `superseded` for ADRs; documents are implicitly `current` unless flagged |
| Code fences | Language-tagged: `rust`, `ts`, `sql`, `json`, `mermaid`, `bash`, `http` |

## Link rules

- All links are relative and end in `.md` (no directory links except `adr/README.md`).
- Anchor links use lower-case hyphenated headings.
- A broken link is a documentation defect; [documentation-maintenance](documentation-maintenance.md) defines the check.

## Review checklist

- [ ] Purpose and scope present and non-overlapping with a sibling document.
- [ ] Every identifier matches the canonical lexical set.
- [ ] External claims cited or flagged `UNVERIFIED`.
- [ ] Acceptance criteria are falsifiable.
- [ ] Related-documents block resolves to real files.

## Dependencies

[project-terminology](project-terminology.md), [documentation-versioning](documentation-versioning.md).

## Acceptance criteria

- A lint pass over `docs/` resolves 100% of relative links.
- No file is empty, no file lacks a Purpose section.
- Terminology audit finds zero synonyms for: release, rollout stage, guardrail, approval, decision, verification.

## Related documents

- [documentation-versioning](documentation-versioning.md)
- [documentation-maintenance](documentation-maintenance.md)
- [documentation-index](documentation-index.md)
