use bytes::Bytes;
use eza::economics::{Cost, CostClasses, CostError, CostInput, resolve_cost};
use eza::engine::{Cache, CacheConfig, GdsfPolicy, PutOptions};

#[test]
fn integer_resolution_precedence_and_telemetry() {
    let mut classes = CostClasses::new();
    classes.set("sql:heavy", 700).unwrap();
    let input = CostInput {
        explicit_micro_usd: Some(900),
        class: Some("sql:heavy".into()),
        cost_ms: Some(3),
        observed_fill_ms: Some(8),
    };
    let resolved = resolve_cost(&input, &classes, Some(10)).unwrap();
    assert_eq!(resolved.cost, Cost { micro_usd: 900 });
    assert_eq!(resolved.class.as_deref(), Some("sql:heavy"));
    assert_eq!(
        resolve_cost(
            &CostInput {
                explicit_micro_usd: None,
                ..input.clone()
            },
            &classes,
            Some(10)
        )
        .unwrap()
        .cost
        .micro_usd,
        700
    );
    let ms = CostInput {
        cost_ms: Some(3),
        observed_fill_ms: Some(8),
        ..Default::default()
    };
    assert_eq!(
        resolve_cost(&ms, &classes, Some(10))
            .unwrap()
            .cost
            .micro_usd,
        30
    );
    assert_eq!(resolve_cost(&ms, &classes, None).unwrap().cost.micro_usd, 0);
    assert_eq!(
        resolve_cost(
            &CostInput {
                cost_ms: None,
                ..ms
            },
            &classes,
            Some(10)
        )
        .unwrap()
        .cost
        .micro_usd,
        80
    );
}

#[test]
fn saturating_conversion_and_unknown_class_validation() {
    let classes = CostClasses::new();
    let input = CostInput {
        cost_ms: Some(u64::MAX),
        ..Default::default()
    };
    assert_eq!(
        resolve_cost(&input, &classes, Some(u64::MAX))
            .unwrap()
            .cost
            .micro_usd,
        u64::MAX
    );
    assert_eq!(
        resolve_cost(
            &CostInput {
                explicit_micro_usd: Some(1),
                class: Some("absent".into()),
                ..Default::default()
            },
            &classes,
            None
        )
        .unwrap_err(),
        CostError::UnknownClass("absent".into())
    );
}

#[test]
fn class_snapshot_survives_registry_update_and_priority_stays_fixed() {
    let mut classes = CostClasses::new();
    classes.set("llm:sonnet", 200).unwrap();
    let mut cache = Cache::new(
        CacheConfig {
            max_entries: 3,
            max_bytes: 1000,
        },
        GdsfPolicy::new(),
    );
    let input = CostInput {
        class: Some("llm:sonnet".into()),
        ..Default::default()
    };
    let old = resolve_cost(&input, &classes, None).unwrap();
    cache
        .put(
            Bytes::from_static(b"old"),
            Bytes::from_static(b"v"),
            PutOptions {
                cost: old.cost,
                class: old.class,
                ..Default::default()
            },
        )
        .unwrap();
    let priority = cache.policy().priority(b"old");
    classes.set("llm:sonnet", 900).unwrap();
    assert_eq!(cache.peek(b"old").unwrap().cost.micro_usd, 200);
    assert_eq!(
        cache.peek(b"old").unwrap().class.as_deref(),
        Some("llm:sonnet")
    );
    assert_eq!(cache.policy().priority(b"old"), priority);
    let new = resolve_cost(&input, &classes, None).unwrap();
    cache
        .put(
            Bytes::from_static(b"new"),
            Bytes::from_static(b"v"),
            PutOptions {
                cost: new.cost,
                class: new.class,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(cache.peek(b"new").unwrap().cost.micro_usd, 900);
    assert_eq!(classes.list()[0].name, "llm:sonnet");
}
