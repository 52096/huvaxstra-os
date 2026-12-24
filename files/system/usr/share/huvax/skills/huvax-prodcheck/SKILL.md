---
name: huvax-prodcheck
description: Offline pre-production verification and release gate engine (4,337 checks, 373 critical release blockers) for auditing codebases with exact file:line citations on Huvax OS.
---

# Huvax ProdCheck — Offline Pre-Production Verification

Query the bundled offline checklist (`/usr/share/huvax/prodcheck/checklist.json`) via **`huvax-prodcheck`** (zero dependencies, works completely offline from any project folder):

```bash
# Critical release blockers for detected stacks
huvax-prodcheck --gate --stack <stack1,stack2> -f json

# Domain-specific checks (security, scale, performance, etc.)
huvax-prodcheck security --area ai -f markdown

# Search checks by keyword
huvax-prodcheck --search "csrf" -f markdown

# Quick shortcut
ujust prodcheck "--gate --limit 25 -f markdown"
```

## Three Non-Negotiable Rules

1. **Evidence, Never Verdicts:** Every evaluated item ends in one of three states:
   - `FINDING` — concrete vulnerability/bug found (MUST cite exact `path/to/file.ext:line` and quote the code).
   - `UNKNOWN` — cannot be settled by code alone (requires dashboard/DNS/env/backup verification).
   - `N/A` — does not apply, with explicit reason.
2. **Every Finding Cites `file:line`:** Never guess line numbers — re-read the exact lines before writing.
3. **`UNKNOWN` is First-Class:** Operational items (WAF, DNSSEC, KMS rotation, backup restores) go in the human pre-flight checklist.

## Audit Flow

1. Detect project stack & surfaces (`package.json`, `Cargo.toml`, `go.mod`, `requirements.txt`, `composer.json`, Docker/K8s, auth, uploads, AI/LLM tools).
2. Run **Pass 1** (`--gate`) for critical release blockers.
3. Run **Pass 2** (`security`, auth/database/authorization) and **Pass 3** (AI/agent prompt-injection & tool gating if applicable).
4. Re-open every cited file to confirm `file:line` accuracy before presenting the final report (`PRODCHECK-REVIEW.md`).
