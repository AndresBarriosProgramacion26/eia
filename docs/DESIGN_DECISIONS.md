# EZÃ design decisions (Phases 1–2)

The cache owns byte values and capacity accounting; eviction policies own indexes only. `put` validates admission before replacing any existing entry and returns evicted entries directly. Sequence IDs use checked `u128` increments; exhaustion rejects writes and does not wrap.

The 64-byte entry overhead is a logical accounting estimate, not allocator RSS. It is counted once by the engine and supplied unchanged to GDSF. Cost classes use write-time snapshots: class updates do not retroactively alter cached cost or policy order. `initial_freq` is either 0 or 1, defaulting to 1.

A later batch will wrap cache and related state in a single mutex for atomic lease and shadow operations. This batch provides storage, eviction, cost resolution, and class registry only. The crate name `eza` is ASCII while the product name is EZÃ.
