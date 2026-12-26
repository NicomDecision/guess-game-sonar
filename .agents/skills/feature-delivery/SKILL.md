---
name: feature-delivery
description: Analyze, plan, implement, and deliver a requested software feature with explicit user approval before making changes. Use for feature requests or when invoked as /feature-delivery.
disable-model-invocation: true
model-selection:
  - high-tier: Sol, Opus, Gemini Argon, DeepSeek Pro
  - mid-tier: Terra, Sonnet, Helium
  - low-tier: Luna, Haiku, DeepSeek Flash, GPT-4.1 mini, Gemini Flash-Lite, or equivalent low-tier models (examples only; subject to availability)
---

# Feature workflow

1. Load and follow the `caveman` and `ponytail` skills, along with applicable `AGENTS.md` instructions and project-specific skills.
2. Delegate file parsing to a low-tier model in every phase, including planning and review. Inspect relevant code and constraints through that delegation. If requirements are unclear, load and follow `grill-me` to clarify them. If it is unavailable, ask the user focused questions instead of guessing.
3. Present a concise plan covering the intended changes, affected areas, and validation. Stop and wait for explicit user approval before making any changes.
4. After approval, delegate substantive implementation to a mid-tier coding model and small text-only edits to a low-tier model. If the scope changes materially, present the revised plan and wait for approval again.
5. Have a high-tier model review the implementation and interpret review findings. Route small text-only fixes to a low-tier model and substantive fixes to a mid-tier model. After any fixes, have a high-tier model review again. Delegate all verification (tests, builds, lint, and formatting checks) and its reporting to a low-tier model after each review round.
6. Ask whether new tests are needed; if so, delegate test authoring to a low-tier coding model, then require another high-tier review and low-tier verification.
7. Ask whether documentation needs updating; if so, delegate documentation authoring to a low-tier coding model, then require another high-tier review and low-tier verification.
8. After the documentation decision and any resulting review and verification, summarize the changes and validation, and propose a commit message using Conventional Commits (`type(scope): description`, with an optional scope). Do not create a commit unless the user explicitly requests one.

## Model selection

- Use a high-tier model, such as Sol or Opus, for planning and code review, including interpreting findings. Use a mid-tier model, such as Terra or Sonnet, for substantive implementation and substantive fixes after review. Test authoring and documentation authoring are explicit exceptions delegated to a low-tier model, as specified in steps 6 and 7. Use a low-tier model, such as Luna, Haiku, DeepSeek Flash, GPT-4.1 mini, Gemini Flash-Lite, or an equivalent low-tier model, for all verification (tests, builds, lint, and formatting checks) and verification reporting, file parsing in every phase, and small text-only edits and fixes. Model names are examples only and depend on availability. Always use the appropriate tier for each task; file parsing delegation applies even during planning and review.
- Check the available agents and models before delegation and select the exact available model ID for each phase. Delegate to a separate high-tier agent when the current model is not high-tier.
- If the required tier is unavailable or cannot be selected, explain the limitation and ask the user how to proceed; do not silently substitute a different tier.
