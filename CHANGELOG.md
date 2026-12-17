# Changelog

## [Unreleased]

## [1.11.0]

- Price GPT-6.3 Astra offline from December 11, including Fast and long context; it has no Ultrafast tier.
- Price GPT-5.6 Sol at its launch rates again from December 1, after its promotion ended on November 30. Earlier usage keeps the promotional rates.

## [1.10.0]

- Combine several Codex homes in one report with `report --codex-homes HOME[,HOME...]`. Each rollout ID counts once across homes, task trees and fork replay resolve across homes, and same-named Desktop Projects merge. `update` and `schedule` stay single-home.
- Fix an exact report of a legacy fork child that could charge its parent's copied history to the child, and stop a copied home from reading rollout files that its metadata places in another home.

## [1.9.0]

- Price GPT-6.2 Astra and Sol offline from November 17, including Fast, Ultrafast, and long context. Restore two historical Codex Priority rates.
- Let `pricing refresh` discover new flagship models when the official pricing table gives their shared context cutoff. Preview each model's rates, cutoff, and remaining gaps together.

## [1.8.0]

- Add ordered API-USD, public-credit and configurable allowance-point estimates with independent coverage, additive schema-1 JSON/JSONL costs, explicit title recipes and pinned schedule settings.
- Add create-only installation of an editable, dated, single-owner Pro 20x weekly quota example; preserve historical credit evidence, calibration assumptions and cloud-coverage limits.

- Add explicit local pricing refresh, dry-run/apply review, reset, and offline research prompts with independently verified proposal imports; retain historical data and report partial coverage.
- Support offline user pricing overlays and standalone catalogs, with custom labels, provenance, and effective-rate inspection across reports, exports, and title valuation.

## [1.7.0]

- Resolve report titles from read-only Codex SQLite metadata using history-mode naming rules, with session-index fallback; add explicit unique-title selection with `report --match-title`.

## [1.6.1]

- Skip title updates for empty names, `Untitled` placeholders, and names beginning with `<`, including when they already have meter suffixes; preserve both title stores and the batch limit for usable names.

## [1.6.0]

- Add reparsed JSONL usage-event exports with physical source locators, priced costs, provenance, and completeness summaries without storing export metadata in the analysis cache.

- Add self-only per-thread detail to project/corpus reports and event-date bounds to exact-thread reports.

## [1.5.0]

- Add an offline `rates` table with exact model filters, historical date selection, proxy targets, context/tier detail, and JSON output.
- Recognize GPT-6.1 Terra with dated Standard/Fast and short/long-context pricing from its October 26 launch; review existing model rates against October 27 official sources.

## [1.4.1]

- Read Zstandard-compressed rollout histories and descendants without external tools.
- Combine paginated session histories without dropping older pages or double-counting copied records; preserve usage, pricing attribution, and turns across page boundaries.

## [1.4.0]

- Price explicit Ultrafast usage for GPT-6 Astra from September 29 and GPT-6.1 Sol from October 8, with dated short/long-context rates and separate report detail.
- Refresh pricing evidence through October 25 and document the 30-minute cache-write assumption now that 12-hour writes are available.

## [1.3.1]

- Clean up release-tooling shell lint and configure repository-specific checks so tap-wide Homebrew style validation passes without blanket warning exclusions.

## [1.3.0]

- Accept `codex://threads/<ID>` deep links in report and explicit title-update selections.
- Generate Bash and Zsh completions with `completions <SHELL>` and install them through Homebrew.

## [1.2.7]

- Skip missing, unreadable, or malformed session rollouts during title updates, warn without pausing the schedule, and preserve the update limit for valid sessions.

## [1.2.6]

- Estimate Auto-review safety checks at $0 from the October 6 documentation observation boundary, assuming ChatGPT sign-in; preserve historical estimates, token totals, and ordinary model rates.

## [1.2.5]

- Add dated GPT-6 Sol, GPT-6 Luna, and GPT-6.1 Sol pricing; restore GPT-5.4/5.5 and Pro long-context pricing to evidenced launch boundaries.
- Document the pricing refresh procedure, source evidence, and historical limitations.

## [1.2.4]

- Streamline human reports with compact identity, nested token components, scoped turn time, conditional model detail, and concise pricing qualifications while preserving full JSON provenance.

## [1.2.3]

- Add GPT-6 Astra pricing for Standard, Fast, cache writes, and long context from September 3; correct Sol's reduced-price start date to August 21.

## [1.2.2]

- Keep macOS Homebrew LaunchAgents on the stable `opt` executable path across upgrades.

## [1.2.1]

- Developer ID-sign and notarize macOS release binaries before packaging and publication.

## [1.2.0]

- Price `codex-auto-review` through its dated GPT-5.4 and GPT-5.6 Luna proxy history and expose the qualified mapping in human and structured reports.
- Condense human service-tier output, wrap pricing provenance, render intentional empty-model states, and erase stale progress-line text.

## [1.1.0]

- Exclude proven legacy-fork rollout replay from usage totals while preserving the first genuine child request.

## [1.0.0]

- Add inclusive local-calendar corpus and project reports with explicit date bounds, composable grouping, sparse or explicit empty buckets, and metadata-backed candidate pruning.
- Reuse an existing rollout cache read-only when write access is unavailable, with explicit warnings when the cache cannot be updated or created.

## [0.9.0]

- Attribute rollout usage to Standard, Fast, or unavailable service tiers, with current Fast and long-context pricing plus per-model tier detail.

## [0.8.2]

- Cache derived rollout analysis in an app-owned SQLite database, add selected-workset `--refresh`, and avoid unrelated rollout processing during exact, project, and update commands.
- Add a source-building Homebrew formula, locked release builds, and GitHub provenance attestations for release assets.

## [0.8.1]

- Avoid opening unrelated Codex rollout files for exact task reports and bounded title updates while preserving descendant reconciliation.

## [0.8.0]

- Add lifetime Desktop Project reports with progress, compact human output, per-model agent-turn durations, and incomplete-cost explanations.

## [0.7.1]

- Document current unsigned-release guidance and the Linux systemd scheduler decision.

## [0.7.0]

- Add current-user Linux systemd scheduling for idle title updates.

## [0.6.0]

- Add static Linux musl x86_64 and aarch64 archives for reporting and title updates.

## [0.5.2]

- Improve first-report onboarding with a visual quick start and session-ID guidance.

## [0.5.1]

- Add first-report onboarding and self-documenting command help.

## [0.5.0]

- Add current-user Windows Task Scheduler lifecycle management for idle title updates, including bounded status, safe removal, and deferred self-uninstall.

## [0.4.0]

- Add native Windows x64 reporting and title updates with a checksummed release archive.

## [0.3.0]

- Add current-user macOS scheduling for idle title updates, with bounded status, circuit breaking, and safe removal or uninstall.

## [0.2.0]

- Add dry-run and explicit-apply macOS root-task title updates with configurable cost and token metrics, bounded width, and dual-store recovery.

## [0.1.0]

- Add read-only exact-ID cost reporting for macOS Universal 2, with human and JSON output.
