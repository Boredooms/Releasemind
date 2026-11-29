# ADR-028: AI-assisted code changes open pull requests only on explicit request
## Status
Accepted — 2026-11-29.
## Context
Users want to describe a change in plain language, see the model's edit, and turn it into a pull request on the project's repository without leaving ReleaseMind. The GitHub App already has contents and pull request write access on the selected repository. [ADR-020](adr-020-ai-analysis-boundaries.md) keeps AI advisory: it never authorises a rollout.
## Decision
1. `GET /api/v1/integrations/github/files?project_id=` lists text files up to 40 KB on the default branch of the project's repository.
2. `POST /api/v1/integrations/github/ai-edit` sends one file and the instruction to the configured NVIDIA model and returns the original, the proposed content and the blob sha it was based on. It writes nothing to GitHub. Usage is metered as `code_change`.
3. `POST /api/v1/integrations/github/pull-requests` is a separate request made by a person after reviewing the diff. It refuses with `github.file_changed` when the file's sha moved since the proposal, then creates a `releasemind/change-*` branch, commits the reviewed content, and opens a pull request whose description says it was AI-assisted, which model, and who opened it.
4. ReleaseMind never merges. The pull request's webhook links it to the project's open release like any other pull request (ADR-024). An audit entry `github.pull_request.opened` records the branch, commit, path, number and whether AI was involved.
5. Paths are validated as repository-relative (no `..`, restricted characters) before they reach a GitHub URL. Both write steps need `release:create`.
## Rationale
- Separating propose from open keeps a person between the model and the repository, matching ADR-020.
- The sha check guarantees the diff a person approved is the diff that lands.
## Consequences
| Positive | Negative |
| --- | --- |
| Plain-language edits become reviewable pull requests in one place | One file per change; multi-file edits need several pull requests |
| Every AI-assisted pull request is labelled and audited | File content (up to 40 KB) is sent to the AI provider |
Rejected: opening pull requests automatically from the model's output (no human between model and repository), committing straight to the default branch (bypasses review), merging from ReleaseMind (merge belongs to the repository's own rules).
## Related
- [ADR-020](adr-020-ai-analysis-boundaries.md)
- [ADR-024](adr-024-github-connection-flow.md)
- [ADR-023](adr-023-nvidia-advisory-adapter.md)