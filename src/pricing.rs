use std::collections::{BTreeMap, HashMap};

pub(crate) mod catalog;
pub(crate) mod proposal;
mod proposal_support;
use catalog::{Band, PointKey, Tier};

use serde::{Deserialize, Deserializer, Serialize};
use thiserror::Error;
use time::macros::datetime;
use time::{Date, OffsetDateTime};

const FIRST_PERSISTED_FAST_RELEASE: OffsetDateTime = datetime!(2026-07-09 16:47:12 UTC);

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Usage {
    pub input: u64,
    pub cached_input: u64,
    pub cache_write_input: u64,
    pub output: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) enum ServiceTier {
    Standard,
    AssumedStandard,
    Fast,
    Ultrafast,
    Unpriced(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CostResult {
    pub known: f64,
    pub complete: Option<f64>,
}

#[derive(Clone)]
pub(crate) struct Catalog {
    pub(crate) cost_context: crate::costs::Context,
    points: BTreeMap<PointKey, Rates>,
    overlay: Option<catalog::Overlay>,
    as_of: String,
    source: String,
    histories: HashMap<String, Vec<PricePoint>>,
    long_context_thresholds: HashMap<String, u64>,
    proxies: HashMap<String, Vec<ProxyPoint>>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct ProxyPoint {
    #[serde(default, deserialize_with = "deserialize_optional_date")]
    effective_from: Option<Date>,
    target: String,
}

impl ProxyPoint {
    pub(crate) fn effective_from(&self) -> Option<Date> {
        self.effective_from
    }

    pub(crate) fn target(&self) -> &str {
        &self.target
    }
}

#[derive(Clone, Copy, Deserialize)]
struct PricePoint {
    #[serde(deserialize_with = "deserialize_date")]
    effective_from: Date,
    input: Option<f64>,
    cached_input: Option<f64>,
    cache_write_input: Option<f64>,
    output: Option<f64>,
    fast: Option<Rates>,
    ultrafast: Option<Rates>,
    long_context: Option<TierRates>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rates {
    pub(crate) input: Option<f64>,
    pub(crate) cached_input: Option<f64>,
    pub(crate) cache_write_input: Option<f64>,
    pub(crate) output: Option<f64>,
}

impl Rates {
    fn values(self) -> impl Iterator<Item = f64> {
        [
            self.input,
            self.cached_input,
            self.cache_write_input,
            self.output,
        ]
        .into_iter()
        .flatten()
    }
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct CatalogMetadata {
    pub mode: &'static str,
    pub version: String,
    pub embedded_version: Option<String>,
    pub label: Option<String>,
    pub bases: Vec<catalog::Basis>,
}

#[derive(Serialize)]
pub(crate) struct RateTable {
    pub(crate) metadata: CatalogMetadata,
    pub(crate) catalog_as_of: Option<String>,
    pub(crate) effective_on: Option<String>,
    source: Option<String>,
    units: &'static str,
    cache_write_lifetime: &'static str,
    pub(crate) rows: Vec<RateRow>,
}

#[derive(Serialize)]
pub(crate) struct RateRow {
    pub(crate) model: String,
    pub(crate) priced_as: String,
    pub(crate) effective_from: String,
    pub(crate) proxy_effective_from: Option<String>,
    pub(crate) tier: &'static str,
    pub(crate) min_input_tokens: u64,
    pub(crate) max_input_tokens: Option<u64>,
    #[serde(flatten)]
    rates: Rates,
}

impl RateRow {
    pub(crate) fn components(&self) -> [Option<f64>; 4] {
        [
            self.rates.input,
            self.rates.cached_input,
            self.rates.cache_write_input,
            self.rates.output,
        ]
    }
}

#[derive(Clone, Copy, Deserialize)]
struct TierRates {
    standard: Option<Rates>,
    fast: Option<Rates>,
    ultrafast: Option<Rates>,
}

impl PricePoint {
    fn rates(self, long_context: bool, tier: &ServiceTier) -> Option<Rates> {
        if long_context {
            let rates = self.long_context?;
            return match tier {
                ServiceTier::Standard | ServiceTier::AssumedStandard => rates.standard,
                ServiceTier::Fast => rates.fast,
                ServiceTier::Ultrafast => rates.ultrafast,
                ServiceTier::Unpriced(_) => None,
            };
        }
        match tier {
            ServiceTier::Standard | ServiceTier::AssumedStandard => Some(Rates {
                input: self.input,
                cached_input: self.cached_input,
                cache_write_input: self.cache_write_input,
                output: self.output,
            })
            .filter(|rates| *rates != Rates::default()),
            ServiceTier::Fast => self.fast,
            ServiceTier::Ultrafast => self.ultrafast,
            ServiceTier::Unpriced(_) => None,
        }
    }

    fn rate_sets(self) -> impl Iterator<Item = Rates> {
        let mut rates = vec![Rates {
            input: self.input,
            cached_input: self.cached_input,
            cache_write_input: self.cache_write_input,
            output: self.output,
        }];
        rates.extend(self.fast);
        rates.extend(self.ultrafast);
        if let Some(long_context) = self.long_context {
            rates.extend(long_context.standard);
            rates.extend(long_context.fast);
            rates.extend(long_context.ultrafast);
        }
        rates.into_iter()
    }
}

fn deserialize_date<'de, D>(deserializer: D) -> Result<Date, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    Date::parse(
        &value,
        time::macros::format_description!("[year]-[month]-[day]"),
    )
    .map_err(serde::de::Error::custom)
}

fn deserialize_optional_date<'de, D>(deserializer: D) -> Result<Option<Date>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)?
        .map(|value| {
            Date::parse(
                &value,
                time::macros::format_description!("[year]-[month]-[day]"),
            )
            .map_err(serde::de::Error::custom)
        })
        .transpose()
}

#[derive(Deserialize)]
struct RawCatalog {
    #[serde(default)]
    as_of: String,
    #[serde(default)]
    source: String,
    histories: HashMap<String, Vec<PricePoint>>,
    #[serde(default)]
    long_context_thresholds: HashMap<String, u64>,
    proxies: HashMap<String, Vec<ProxyPoint>>,
}

#[derive(Debug, Error)]
pub(crate) enum PricingError {
    #[error("external pricing: {0}; delete or regenerate the external file")]
    External(String),
    #[error("invalid external pricing: {0}; delete or regenerate the external file")]
    Overlay(String),
    #[error("no catalog rates for {model} at the selected date")]
    NoRates { model: String },
    #[error("invalid pricing JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("negative rate for {model} effective {effective_from}")]
    NegativeRate { model: String, effective_from: Date },
    #[error("non-increasing effective date for {model}: {effective_from}")]
    NonIncreasingEffectiveDate { model: String, effective_from: Date },
    #[error("proxy {proxy} has no target history: {target}")]
    UnresolvedProxy { proxy: String, target: String },
    #[error("proxy has no target points: {0}")]
    EmptyProxyHistory(String),
    #[error("proxy {0} has an undated target after its first point")]
    InvalidProxyBaseline(String),
    #[error("non-increasing proxy date for {proxy}: {effective_from}")]
    NonIncreasingProxyDate { proxy: String, effective_from: Date },
    #[error("invalid long-context threshold model: {0}")]
    InvalidLongContextThreshold(String),
}

impl Catalog {
    pub(crate) fn rate_table(
        &self,
        model: Option<&str>,
        at: Option<Date>,
    ) -> Result<RateTable, PricingError> {
        let mut models = match model {
            Some(model) => vec![model],
            None => self
                .histories
                .keys()
                .chain(self.proxies.keys())
                .map(String::as_str)
                .collect(),
        };
        models.sort_unstable();
        let mut rows = Vec::new();
        for model in models {
            let Some((target, proxy_date, point)) = self.price_point(model, at) else {
                continue;
            };
            let threshold = self.long_context_thresholds.get(target).copied();
            for (tier, name) in [
                (ServiceTier::Standard, "standard"),
                (ServiceTier::Fast, "fast"),
                (ServiceTier::Ultrafast, "ultrafast"),
            ] {
                if self.select_rates(target, &tier, false, at).is_none()
                    && self.select_rates(target, &tier, true, at).is_none()
                {
                    continue;
                }
                for long in [false, true] {
                    if long && threshold.is_none() {
                        continue;
                    }
                    let selected = self.select_rates(target, &tier, long, at);
                    let effective_from = selected
                        .as_ref()
                        .map(|(date, _)| date.clone())
                        .unwrap_or_else(|| point.effective_from.to_string());
                    let rates = selected.map(|(_, rates)| rates).unwrap_or(Rates {
                        input: None,
                        cached_input: None,
                        cache_write_input: None,
                        output: None,
                    });
                    rows.push(RateRow {
                        model: model.into(),
                        priced_as: target.into(),
                        effective_from,
                        proxy_effective_from: proxy_date.map(|date| date.to_string()),
                        tier: name,
                        min_input_tokens: if long { threshold.unwrap() + 1 } else { 0 },
                        max_input_tokens: if long { None } else { threshold },
                        rates,
                    });
                }
            }
        }
        if rows.is_empty()
            && let Some(model) = model
        {
            return Err(PricingError::NoRates {
                model: model.into(),
            });
        }
        Ok(RateTable {
            metadata: self.metadata(),
            catalog_as_of: (self.metadata().mode != "standalone").then(|| self.as_of.clone()),
            effective_on: at.map(|date| date.to_string()),
            source: (self.metadata().mode != "standalone").then(|| self.source.clone()),
            units: "USD per 1M tokens",
            cache_write_lifetime: "30m",
            rows,
        })
    }

    fn price_point<'a>(
        &'a self,
        model: &'a str,
        at: Option<Date>,
    ) -> Option<(&'a str, Option<Date>, PricePoint)> {
        let (target, proxy_date) = match self.proxies.get(model) {
            None => (model, None),
            Some(points) => {
                let point = match at {
                    None => points.last(),
                    Some(at) => points
                        .iter()
                        .rev()
                        .find(|point| point.effective_from.is_none_or(|date| date <= at)),
                }?;
                (point.target(), point.effective_from)
            }
        };
        let date = at.map(|d| d.to_string());
        let key = self
            .points
            .keys()
            .filter(|k| k.model == target && date.as_ref().is_none_or(|d| &k.effective_from <= d))
            .max_by_key(|k| &k.effective_from)?;
        let effective_from = Date::parse(
            &key.effective_from,
            time::macros::format_description!("[year]-[month]-[day]"),
        )
        .ok()?;
        Some((
            target,
            proxy_date,
            PricePoint {
                effective_from,
                input: None,
                cached_input: None,
                cache_write_input: None,
                output: None,
                fast: None,
                ultrafast: None,
                long_context: None,
            },
        ))
    }

    pub(crate) fn embedded() -> Result<Self, PricingError> {
        Self::parse(include_str!("../data/model-prices.json"))
    }

    fn parse(prices: &str) -> Result<Self, PricingError> {
        let raw: RawCatalog = serde_json::from_str(prices)?;

        for (model, history) in &raw.histories {
            let mut previous = None;
            for point in history {
                if point.rate_sets().any(|rates| {
                    [
                        rates.input,
                        rates.cached_input,
                        rates.cache_write_input,
                        rates.output,
                    ]
                    .into_iter()
                    .flatten()
                    .any(|rate| rate < 0.0)
                }) {
                    return Err(PricingError::NegativeRate {
                        model: model.clone(),
                        effective_from: point.effective_from,
                    });
                }
                if previous.is_some_and(|date| point.effective_from <= date) {
                    return Err(PricingError::NonIncreasingEffectiveDate {
                        model: model.clone(),
                        effective_from: point.effective_from,
                    });
                }
                previous = Some(point.effective_from);
            }
        }

        for (model, threshold) in &raw.long_context_thresholds {
            if *threshold == 0 || !raw.histories.contains_key(model) {
                return Err(PricingError::InvalidLongContextThreshold(model.clone()));
            }
        }

        for (proxy, points) in &raw.proxies {
            if points.is_empty() {
                return Err(PricingError::EmptyProxyHistory(proxy.clone()));
            }
            let mut previous = None;
            for (index, point) in points.iter().enumerate() {
                if !raw.histories.contains_key(&point.target) {
                    return Err(PricingError::UnresolvedProxy {
                        proxy: proxy.clone(),
                        target: point.target.clone(),
                    });
                }
                let Some(effective_from) = point.effective_from else {
                    if index > 0 {
                        return Err(PricingError::InvalidProxyBaseline(proxy.clone()));
                    }
                    continue;
                };
                if previous.is_some_and(|date| effective_from <= date) {
                    return Err(PricingError::NonIncreasingProxyDate {
                        proxy: proxy.clone(),
                        effective_from,
                    });
                }
                previous = Some(effective_from);
            }
        }

        let mut points = BTreeMap::new();
        for (model, history) in &raw.histories {
            for point in history {
                for (tier, service) in [
                    (Tier::Standard, ServiceTier::Standard),
                    (Tier::Fast, ServiceTier::Fast),
                    (Tier::Ultrafast, ServiceTier::Ultrafast),
                ] {
                    for (context, long) in [(Band::Short, false), (Band::Long, true)] {
                        if let Some(rates) = point.rates(long, &service) {
                            points.insert(
                                PointKey {
                                    model: model.clone(),
                                    tier,
                                    context,
                                    effective_from: point.effective_from.to_string(),
                                },
                                rates,
                            );
                        }
                    }
                }
            }
        }
        Ok(Self {
            cost_context: crate::costs::Context::default(),
            points,
            overlay: None,
            as_of: raw.as_of,
            source: raw.source,
            histories: raw.histories,
            long_context_thresholds: raw.long_context_thresholds,
            proxies: raw.proxies,
        })
    }

    pub(crate) fn cost(
        &self,
        model: &str,
        at: Option<OffsetDateTime>,
        tier: &ServiceTier,
        usage: Usage,
    ) -> CostResult {
        if matches!(tier, ServiceTier::Fast)
            && at.is_some_and(|at| at < FIRST_PERSISTED_FAST_RELEASE)
        {
            return CostResult {
                known: 0.0,
                complete: None,
            };
        }
        let Some((target, _, _)) = self.price_point(model, at.map(|at| at.date())) else {
            return CostResult {
                known: 0.0,
                complete: None,
            };
        };
        let long_context = self
            .long_context_thresholds
            .get(target)
            .is_some_and(|threshold| usage.input > *threshold);
        let Some((_, rates)) =
            self.select_rates(target, tier, long_context, at.map(|at| at.date()))
        else {
            return CostResult {
                known: 0.0,
                complete: None,
            };
        };

        let uncached = usage
            .input
            .saturating_sub(usage.cached_input.saturating_add(usage.cache_write_input));
        let mut known = 0.0;
        let mut complete = true;
        for (tokens, rate) in [
            (uncached, rates.input),
            (usage.cached_input, rates.cached_input),
            (usage.cache_write_input, rates.cache_write_input),
            (usage.output, rates.output),
        ] {
            match rate {
                Some(rate) => known += tokens as f64 * rate / 1_000_000.0,
                None if tokens > 0 => complete = false,
                None => {}
            }
        }
        CostResult {
            known,
            complete: complete.then_some(known),
        }
    }

    pub(crate) fn metadata(&self) -> CatalogMetadata {
        let Some(o) = &self.overlay else {
            return CatalogMetadata {
                mode: "embedded",
                version: self.as_of.clone(),
                embedded_version: Some(self.as_of.clone()),
                label: None,
                bases: vec![catalog::Basis::Official],
            };
        };
        let mut bases = Vec::new();
        for basis in o
            .points
            .iter()
            .map(|p| p.basis)
            .chain(o.removals.iter().map(|p| p.basis))
            .chain(o.thresholds.iter().map(|p| p.basis))
            .chain(o.proxies.iter().map(|p| p.basis))
        {
            if !bases.contains(&basis) {
                bases.push(basis);
            }
        }
        let standalone = o.base.as_deref() == Some("none");
        if !standalone && !bases.contains(&catalog::Basis::Official) {
            bases.push(catalog::Basis::Official);
        }
        CatalogMetadata {
            mode: if standalone {
                "standalone"
            } else {
                "embedded + overlay"
            },
            version: o.version.clone(),
            embedded_version: (!standalone).then(|| self.as_of.clone()),
            label: o.label.clone(),
            bases,
        }
    }

    pub(crate) fn as_of(&self) -> &str {
        &self.as_of
    }

    pub(crate) fn source(&self) -> &str {
        &self.source
    }

    pub(crate) fn proxies(&self) -> &HashMap<String, Vec<ProxyPoint>> {
        &self.proxies
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    #[test]
    fn ultrafast_uses_its_own_effective_date_context_and_component_rates() {
        let catalog = Catalog::embedded().unwrap();
        for (model, boundary, short, long) in [
            (
                "gpt-6-astra",
                datetime!(2026-09-29 0:00 UTC),
                20.43,
                38.61012,
            ),
            (
                "gpt-6.1-sol",
                datetime!(2026-10-08 0:00 UTC),
                4.08,
                7.710024,
            ),
        ] {
            // 252K ordinary input, 10K reads, 10K writes, and 15K output.
            // Above the threshold, all components use long-context rates.
            for (input, expected) in [(272_000, short), (272_001, long)] {
                let usage = Usage {
                    input,
                    cached_input: 10_000,
                    cache_write_input: 10_000,
                    output: 15_000,
                };
                let before = Some(boundary - time::Duration::seconds(1));
                assert_eq!(
                    catalog
                        .cost(model, before, &ServiceTier::Ultrafast, usage)
                        .complete,
                    None
                );
                for at in [Some(boundary), None] {
                    let cost = catalog.cost(model, at, &ServiceTier::Ultrafast, usage);
                    assert!((cost.complete.unwrap() - expected).abs() < 1e-12, "{model}");
                }
                // Adding a tier must not reprice Standard or Fast history.
                for tier in [ServiceTier::Standard, ServiceTier::Fast] {
                    assert_eq!(
                        catalog.cost(model, before, &tier, usage),
                        catalog.cost(model, Some(boundary), &tier, usage)
                    );
                }
                assert_eq!(
                    catalog
                        .cost("gpt-6-sol", None, &ServiceTier::Ultrafast, usage)
                        .complete,
                    None
                );
            }
        }
    }

    #[test]
    fn prices_new_sol_terra_and_luna_models_by_release_context_and_tier() {
        let catalog = Catalog::embedded().unwrap();
        // Independent totals include 10K cache reads, 10K cache writes, 15K output.
        for (model, release, short, long) in [
            ("gpt-6-sol", datetime!(2026-09-22 0:00 UTC), 0.681, 1.287004),
            (
                "gpt-6-luna",
                datetime!(2026-09-22 0:00 UTC),
                0.03405,
                0.0643502,
            ),
            (
                "gpt-6.1-sol",
                datetime!(2026-09-29 0:00 UTC),
                0.680,
                1.285004,
            ),
            (
                "gpt-6.1-terra",
                datetime!(2026-10-26 0:00 UTC),
                0.340,
                0.642502,
            ),
            (
                "gpt-6.2-astra",
                datetime!(2026-11-17 0:00 UTC),
                2.720,
                5.140016,
            ),
            (
                "gpt-6.2-sol",
                datetime!(2026-11-17 0:00 UTC),
                0.680,
                1.285004,
            ),
            (
                "gpt-6.3-astra",
                datetime!(2026-12-11 0:00 UTC),
                2.720,
                5.140016,
            ),
        ] {
            for (input, standard) in [(272_000, short), (272_001, long)] {
                let usage = Usage {
                    input,
                    cached_input: 10_000,
                    cache_write_input: 10_000,
                    output: 15_000,
                };
                if matches!(model, "gpt-6.1-terra" | "gpt-6.3-astra") {
                    assert_eq!(
                        catalog
                            .cost(model, None, &ServiceTier::Ultrafast, usage)
                            .complete,
                        None
                    );
                }
                for (tier, expected) in [
                    (ServiceTier::Standard, standard),
                    (ServiceTier::Fast, standard * 2.0),
                ] {
                    let cost = catalog.cost(model, Some(release), &tier, usage);
                    assert!((cost.complete.unwrap() - expected).abs() < 1e-12, "{model}");
                    assert_eq!(catalog.cost(model, None, &tier, usage), cost);
                    assert_eq!(
                        catalog
                            .cost(
                                model,
                                Some(release - time::Duration::seconds(1)),
                                &tier,
                                usage
                            )
                            .complete,
                        None
                    );
                }
            }
        }
    }

    #[test]
    fn pro_long_context_requires_evidenced_rates() {
        let catalog = Catalog::embedded().unwrap();
        for (model, boundary) in [
            ("gpt-5.4-pro", datetime!(2026-03-05 0:00 UTC)),
            ("gpt-5.5-pro", datetime!(2026-04-24 0:00 UTC)),
        ] {
            let short = Usage {
                input: 272_000,
                output: 10_000,
                ..Usage::default()
            };
            let long = Usage {
                input: 272_001,
                ..short
            };
            let before = boundary - time::Duration::seconds(1);
            for at in [boundary, datetime!(2026-09-29 0:00 UTC)] {
                let cost = catalog.cost(model, Some(at), &ServiceTier::Standard, short);
                assert!((cost.complete.unwrap() - 9.96).abs() < 1e-12);
            }
            assert_eq!(
                catalog
                    .cost(model, Some(before), &ServiceTier::Standard, long)
                    .complete,
                None
            );
            let cost = catalog.cost(model, Some(boundary), &ServiceTier::Standard, long);
            assert!((cost.complete.unwrap() - 19.02006).abs() < 1e-12);
            assert_eq!(
                catalog
                    .cost(model, Some(boundary), &ServiceTier::Fast, long)
                    .complete,
                None
            );
            assert_eq!(
                catalog
                    .cost(
                        model,
                        Some(boundary),
                        &ServiceTier::Standard,
                        Usage {
                            cached_input: 1,
                            ..long
                        }
                    )
                    .complete,
                None
            );
        }
    }

    #[test]
    fn standard_long_context_uses_launch_rates_before_august() {
        let catalog = Catalog::embedded().unwrap();
        let usage = Usage {
            input: 272_001,
            cached_input: 10_000,
            output: 15_000,
            ..Usage::default()
        };
        for (model, boundary, expected) in [
            ("gpt-5.4", datetime!(2026-03-05 0:00 UTC), 1.652505),
            ("gpt-5.5", datetime!(2026-04-24 0:00 UTC), 3.30501),
        ] {
            assert_eq!(
                catalog
                    .cost(
                        model,
                        Some(boundary - time::Duration::seconds(1)),
                        &ServiceTier::Standard,
                        usage
                    )
                    .complete,
                None
            );
            for at in [boundary, datetime!(2026-08-21 12:00 UTC)] {
                assert!(
                    (catalog
                        .cost(model, Some(at), &ServiceTier::Standard, usage)
                        .complete
                        .unwrap()
                        - expected)
                        .abs()
                        < 1e-12
                );
            }
        }
    }

    #[test]
    fn prices_astra_from_release_across_context_and_tiers() {
        let catalog = Catalog::embedded().unwrap();
        let release = datetime!(2026-09-03 0:00 UTC);
        for (input, standard, fast) in [(272_000, 3.405, 6.81), (272_001, 6.43502, 12.87004)] {
            let usage = Usage {
                input,
                cached_input: 10_000,
                cache_write_input: 10_000,
                output: 15_000,
            };
            for (tier, expected) in [(ServiceTier::Standard, standard), (ServiceTier::Fast, fast)] {
                let cost = catalog.cost("gpt-6-astra", Some(release), &tier, usage);
                assert!((cost.complete.unwrap() - expected).abs() < 1e-12);
                assert_eq!(catalog.cost("gpt-6-astra", None, &tier, usage), cost);
                assert_eq!(
                    catalog
                        .cost(
                            "gpt-6-astra",
                            Some(release - time::Duration::seconds(1)),
                            &tier,
                            usage
                        )
                        .complete,
                    None
                );
            }
        }
    }

    #[test]
    fn sol_discount_starts_august_21_and_preserves_prior_prices() {
        let catalog = Catalog::embedded().unwrap();
        let effective = datetime!(2026-08-21 0:00 UTC);
        let usage = Usage {
            input: 100_000,
            cached_input: 10_000,
            cache_write_input: 10_000,
            output: 10_000,
        };
        for model in ["gpt-5.6-sol", "gpt-5.6"] {
            for (tier, before, after) in [
                (ServiceTier::Standard, 0.7675, 0.574),
                (ServiceTier::Fast, 1.535, 1.148),
            ] {
                for (at, expected) in [
                    (effective - time::Duration::seconds(1), before),
                    (effective, after),
                ] {
                    let cost = catalog
                        .cost(model, Some(at), &tier, usage)
                        .complete
                        .unwrap();
                    assert!((cost - expected).abs() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn sol_launch_rates_return_december_1_across_context_and_tiers() {
        let catalog = Catalog::embedded().unwrap();
        let effective = datetime!(2026-12-01 0:00 UTC);
        // Independent totals include 10K cache reads, 10K cache writes, 15K output.
        for (input, tier, promotion, launch) in [
            (272_000, ServiceTier::Standard, 1.362, 1.7775),
            (272_001, ServiceTier::Standard, 2.574008, 3.33001),
            (272_000, ServiceTier::Fast, 2.724, 3.555),
            (272_001, ServiceTier::Fast, 5.148016, 6.66002),
        ] {
            let usage = Usage {
                input,
                cached_input: 10_000,
                cache_write_input: 10_000,
                output: 15_000,
            };
            for model in ["gpt-5.6-sol", "gpt-5.6"] {
                for (at, expected) in [
                    (Some(effective - time::Duration::seconds(1)), promotion),
                    (Some(effective), launch),
                    (None, launch),
                ] {
                    let cost = catalog.cost(model, at, &tier, usage).complete.unwrap();
                    assert!((cost - expected).abs() < 1e-12, "{model} {tier:?} {input}");
                }
            }
        }
    }

    #[test]
    fn selects_the_rate_effective_at_the_event_time() {
        let catalog = Catalog::embedded().unwrap();
        let before = datetime!(2026-07-29 12:00 UTC);
        let after = datetime!(2026-07-30 12:00 UTC);
        let usage = Usage {
            output: 1_000_000,
            ..Usage::default()
        };

        assert_eq!(
            catalog
                .cost("gpt-5.6-terra", Some(before), &ServiceTier::Standard, usage)
                .complete,
            Some(15.0)
        );
        assert_eq!(
            catalog
                .cost("gpt-5.6-terra", Some(after), &ServiceTier::Standard, usage)
                .complete,
            Some(12.0)
        );
    }

    #[test]
    fn selects_service_tier_context_and_effective_date() {
        let catalog = Catalog::embedded().unwrap();
        let before_fast_markers = datetime!(2026-07-09 16:47:11 UTC);
        let first_stable_fast_marker = datetime!(2026-07-09 16:47:12 UTC);
        let effective = datetime!(2026-08-22 12:00 UTC);
        let short = Usage {
            input: 272_000,
            ..Usage::default()
        };
        let long = Usage {
            input: 272_001,
            ..Usage::default()
        };

        let cases = [
            (ServiceTier::Standard, short, 1.088),
            (ServiceTier::Standard, long, 2.176008),
            (ServiceTier::Fast, short, 2.176),
            (ServiceTier::Fast, long, 4.352016),
        ];
        for (tier, usage, expected) in cases {
            let actual = catalog
                .cost("gpt-5.6-sol", Some(effective), &tier, usage)
                .complete
                .unwrap();
            assert!((actual - expected).abs() < 1e-12, "{tier:?}");
        }
        assert_eq!(
            catalog
                .cost(
                    "gpt-5.6-sol",
                    Some(before_fast_markers),
                    &ServiceTier::Fast,
                    short,
                )
                .complete,
            None
        );
        let historical_fast_cases = [
            ("gpt-5.6-sol", 2.72),
            ("gpt-5.6-terra", 1.36),
            ("gpt-5.5", 3.4),
        ];
        for (model, expected) in historical_fast_cases {
            let actual = catalog
                .cost(
                    model,
                    Some(first_stable_fast_marker),
                    &ServiceTier::Fast,
                    short,
                )
                .complete
                .unwrap();
            assert!((actual - expected).abs() < 1e-12, "{model}");
        }
    }

    #[test]
    fn unknown_or_unpublished_rates_preserve_only_known_cost() {
        let catalog = Catalog::embedded().unwrap();
        let input = Usage {
            input: 1_000_000,
            ..Usage::default()
        };
        let mixed = Usage {
            input: 1_000_000,
            cached_input: 1,
            ..Usage::default()
        };

        assert_eq!(
            catalog
                .cost("unknown", None, &ServiceTier::Standard, input)
                .complete,
            None
        );
        let result = catalog.cost("gpt-5.2-pro", None, &ServiceTier::Standard, mixed);
        assert_eq!(result.known, 20.999979);
        assert_eq!(result.complete, None);
    }

    #[test]
    fn resolves_a_proxy_to_its_target_history() {
        let catalog = Catalog::embedded().unwrap();
        let usage = Usage {
            output: 1_000_000,
            ..Usage::default()
        };

        assert_eq!(
            catalog
                .cost("gpt-5.6", None, &ServiceTier::Standard, usage)
                .complete,
            Some(30.0)
        );
    }

    #[test]
    fn selects_effective_proxy_targets_and_latest_missing_time_target() {
        let catalog = Catalog::embedded().unwrap();
        let before = datetime!(2026-07-29 12:00 UTC);
        let boundary = datetime!(2026-07-30 00:00 UTC);
        let usage = Usage {
            output: 1_000_000,
            ..Usage::default()
        };

        assert_eq!(
            catalog
                .cost(
                    "codex-auto-review",
                    Some(before),
                    &ServiceTier::Standard,
                    usage,
                )
                .complete,
            Some(15.0)
        );
        assert_eq!(
            catalog
                .cost(
                    "codex-auto-review",
                    Some(boundary),
                    &ServiceTier::Standard,
                    usage,
                )
                .complete,
            Some(1.2)
        );
        assert_eq!(
            catalog
                .cost("codex-auto-review", None, &ServiceTier::Standard, usage)
                .complete,
            Some(0.0)
        );
        assert_eq!(
            catalog
                .cost("gpt-5.6", Some(before), &ServiceTier::Standard, usage)
                .complete,
            Some(30.0)
        );
    }

    #[test]
    fn auto_review_is_free_from_the_documented_chatgpt_policy_boundary() {
        let catalog = Catalog::embedded().unwrap();
        let boundary = datetime!(2026-10-06 0:00 UTC);
        let usage = Usage {
            input: 1_000_000,
            cached_input: 100_000,
            cache_write_input: 100_000,
            output: 1_000_000,
        };
        for tier in [
            ServiceTier::Standard,
            ServiceTier::AssumedStandard,
            ServiceTier::Fast,
        ] {
            let prior = catalog.cost(
                "codex-auto-review",
                Some(boundary - time::Duration::seconds(1)),
                &tier,
                usage,
            );
            assert!(prior.complete.unwrap() > 0.0);
            for at in [
                Some(boundary),
                Some(boundary + time::Duration::days(1)),
                None,
            ] {
                assert_eq!(
                    catalog.cost("codex-auto-review", at, &tier, usage),
                    CostResult {
                        known: 0.0,
                        complete: Some(0.0)
                    },
                );
            }
            assert_eq!(
                prior,
                catalog.cost("gpt-5.6-luna", Some(boundary), &tier, usage)
            );
        }
    }

    #[test]
    fn rejects_invalid_catalogs() {
        enum ExpectedError {
            NegativeRate,
            NonIncreasingDate,
            UnresolvedProxy,
            EmptyProxyHistory,
            InvalidProxyBaseline,
            NonIncreasingProxyDate,
            InvalidLongContextThreshold,
        }

        let cases = [
            (
                "negative rate",
                r#"{"histories":{"model":[{"effective_from":"2026-01-01","input":-1.0,"cached_input":null,"cache_write_input":null,"output":null}]},"proxies":{}}"#,
                ExpectedError::NegativeRate,
            ),
            (
                "equal effective dates",
                r#"{"histories":{"model":[{"effective_from":"2026-01-01","input":1.0,"cached_input":null,"cache_write_input":null,"output":null},{"effective_from":"2026-01-01","input":2.0,"cached_input":null,"cache_write_input":null,"output":null}]},"proxies":{}}"#,
                ExpectedError::NonIncreasingDate,
            ),
            (
                "unresolved proxy",
                r#"{"histories":{},"proxies":{"alias":[{"target":"missing"}]}}"#,
                ExpectedError::UnresolvedProxy,
            ),
            (
                "empty proxy history",
                r#"{"histories":{},"proxies":{"alias":[]}}"#,
                ExpectedError::EmptyProxyHistory,
            ),
            (
                "undated point after first",
                r#"{"histories":{"model":[{"effective_from":"2026-01-01","input":1.0,"cached_input":null,"cache_write_input":null,"output":null}]},"proxies":{"alias":[{"effective_from":"2026-01-01","target":"model"},{"target":"model"}]}}"#,
                ExpectedError::InvalidProxyBaseline,
            ),
            (
                "equal proxy dates",
                r#"{"histories":{"model":[{"effective_from":"2026-01-01","input":1.0,"cached_input":null,"cache_write_input":null,"output":null}]},"proxies":{"alias":[{"effective_from":"2026-01-01","target":"model"},{"effective_from":"2026-01-01","target":"model"}]}}"#,
                ExpectedError::NonIncreasingProxyDate,
            ),
            (
                "threshold without history",
                r#"{"histories":{},"long_context_thresholds":{"missing":272000},"proxies":{}}"#,
                ExpectedError::InvalidLongContextThreshold,
            ),
        ];

        for (name, prices, expected) in cases {
            let error = Catalog::parse(prices).err().unwrap();
            assert!(
                matches!(
                    (expected, error),
                    (
                        ExpectedError::NegativeRate,
                        PricingError::NegativeRate { .. }
                    ) | (
                        ExpectedError::NonIncreasingDate,
                        PricingError::NonIncreasingEffectiveDate { .. }
                    ) | (
                        ExpectedError::UnresolvedProxy,
                        PricingError::UnresolvedProxy { .. }
                    ) | (
                        ExpectedError::EmptyProxyHistory,
                        PricingError::EmptyProxyHistory(_)
                    ) | (
                        ExpectedError::InvalidProxyBaseline,
                        PricingError::InvalidProxyBaseline(_)
                    ) | (
                        ExpectedError::NonIncreasingProxyDate,
                        PricingError::NonIncreasingProxyDate { .. }
                    ) | (
                        ExpectedError::InvalidLongContextThreshold,
                        PricingError::InvalidLongContextThreshold(_)
                    )
                ),
                "{name}"
            );
        }
    }

    #[test]
    fn subtracts_cached_and_cache_write_input_saturating_at_zero() {
        let catalog = Catalog::embedded().unwrap();
        let usage = Usage {
            input: 100,
            cached_input: 80,
            cache_write_input: 30,
            ..Usage::default()
        };

        let cost = catalog
            .cost(
                "gpt-5.6-sol",
                Some(datetime!(2026-08-22 0:00 UTC)),
                &ServiceTier::Standard,
                usage,
            )
            .complete
            .unwrap();
        assert!((cost - 0.000182).abs() < 1e-15);
    }
}
