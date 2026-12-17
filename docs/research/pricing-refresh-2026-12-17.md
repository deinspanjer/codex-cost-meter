# API pricing refresh — December 17, 2026

Sources retrieved December 17, 2026. Rates are USD per million uncached input, cached input, 30-minute cache-write, and output tokens.

## GPT-6.3 Astra

The [API changelog](https://developers.openai.com/api/docs/changelog#december-2026) dates the `gpt-6.3-astra` launch to December 11. The archived pricing Markdown does not list it [at 01:04 UTC](https://web.archive.org/web/20261211010418id_/https://developers.openai.com/api/docs/pricing.md) and does list it [at 19:05 UTC](https://web.archive.org/web/20261211190550id_/https://developers.openai.com/api/docs/pricing.md). The catalog starts it on December 11. This is an estimator boundary, not an observed billing cutover. The [model page](https://developers.openai.com/api/docs/models/gpt-6.3-astra) places the whole request in the long band above 272,000 input tokens. The page also states that the model does not support Ultrafast mode, so the catalog has no Ultrafast prices for it. The [Codex model guide](https://learn.chatgpt.com/docs/models) lists `gpt-6.3-astra` as a Codex model.

| Tier | Short | Long |
| --- | --- | --- |
| Standard | 8 / 0.40 / 10 / 40 | 16 / 0.80 / 20 / 60 |
| Fast | 16 / 0.80 / 20 / 80 | 32 / 1.60 / 40 / 120 |

The rates are the same as GPT-6.2 Astra's Standard and Fast rates. This is not a proxy relationship: each model keeps its own identity and history. Audio-understanding input and the video tool are billed through counters the rollout does not separate, so they are outside this refresh.

## GPT-5.6 Sol promotion end

The [November 24 pricing capture](https://web.archive.org/web/20261124204219id_/https://developers.openai.com/api/docs/pricing.md) states that "GPT-5.6 Sol’s promotional pricing is available until November 30, 2026". It still lists the promotional rates. The [December 1 capture](https://web.archive.org/web/20261201113333id_/https://developers.openai.com/api/docs/pricing.md) and the current pricing page list the launch rates again. The catalog adds a December 1 point for `gpt-5.6-sol`, which the `gpt-5.6` alias follows. The explicit end date supports this boundary. The source does not state a time zone, and the catalog boundary is day-granular.

| Tier | Short | Long |
| --- | --- | --- |
| Standard | 5 / 0.50 / 6.25 / 30 | 10 / 1.00 / 12.50 / 45 |
| Fast | 10 / 1.00 / 12.50 / 60 | 20 / 2.00 / 25 / 90 |

The promotional rates from August 21 through November 30 are unchanged. GPT-5.6 Terra and Luna are unchanged.

## Audit

A script compared the current official Standard, Fast, and Ultrafast flagship tables with `rates --as-of 2026-12-17 --json` from a clean home. Before the edit, 62 comparable rows matched. The differing rows were the four GPT-5.6 Sol rows and the four missing GPT-6.3 Astra rows. After the edit, all 70 rows match. The `gpt-5.3-codex` specialized-table row also matches. Older GPT-4 rows remain outside the catalog's scope. GPT-5.4 and GPT-5.5 Fast long-context cells remain unpublished and unknown.

The following were not changed:

- **Codex models outside the API catalog.** The Codex guide also mentions `gpt-5.3-codex-spark`. No API price is published for it, so it remains unpriced.
- **Codex retirements.** The guide retires GPT-5.6 Sol, GPT-5.6 Terra, and GPT-5.5 in Codex. Their historical prices stay.
- **Specialized configurations.** Healthcare, Law, Cyber, and Rosalind models, and the new background completion-window discounts, are outside this refresh.
- **Unchanged promotions.** The GPT-6.2 Ultrafast promotion is unchanged: list rates still start March 1, 2027.

Proxy routing was not independently reverified. Public-credit rates are separate data (see [credit evidence](credit-rate-evidence.md)) and were not refreshed.

## Verification

The release binary returned the expected rates on November 30, December 1, December 10, and December 11, for both `gpt-5.6` and `gpt-6.3-astra`. It returned the same results with a home that has a November 18 observed overlay. A clean-home `pricing refresh --dry-run --json` proposed no changes; exit code 3 reported partial source coverage. The focused pricing tests, `just check`, and `git diff --check` passed.
