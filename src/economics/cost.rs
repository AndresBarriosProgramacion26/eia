use super::{CostClasses, CostError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cost {
    pub micro_usd: u64,
}

#[derive(Debug, Clone, Default)]
pub struct CostInput {
    pub explicit_micro_usd: Option<u64>,
    pub class: Option<String>,
    pub cost_ms: Option<u64>,
    /// Observed fill latency; includes scheduling and network time.
    pub observed_fill_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostResolution {
    pub cost: Cost,
    pub class: Option<String>,
    pub supplied_ms: Option<u64>,
    pub observed_fill_ms: Option<u64>,
}

pub fn resolve_cost(
    input: &CostInput,
    classes: &CostClasses,
    ms_to_microusd: Option<u64>,
) -> Result<CostResolution, CostError> {
    // Validate a named class even if an explicit cost takes precedence.
    let class_cost = input
        .class
        .as_deref()
        .map(|name| classes.get(name))
        .transpose()?;
    let amount = input
        .explicit_micro_usd
        .or_else(|| class_cost.map(|class| class.micro_usd))
        .or_else(|| {
            input
                .cost_ms
                .zip(ms_to_microusd)
                .map(|(ms, rate)| ms.saturating_mul(rate))
        })
        .or_else(|| {
            input
                .observed_fill_ms
                .zip(ms_to_microusd)
                .map(|(ms, rate)| ms.saturating_mul(rate))
        })
        .unwrap_or(0);
    Ok(CostResolution {
        cost: Cost { micro_usd: amount },
        class: input.class.clone(),
        supplied_ms: input.cost_ms,
        observed_fill_ms: input.observed_fill_ms,
    })
}
