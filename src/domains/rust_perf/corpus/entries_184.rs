//! Batch 551, Plan 543 R2. Original Rust example of the traversal policy in
//! mlx-vlm PR #2941 (MIT), a2301acb35e488bb565178b3715c849bf7aa8b98,
//! `mlx_vlm/generate/common.py`, `quantize_uniform`.

use crate::domains::rust_perf::PerfRule;

pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "kv-quantization-recursion-covers-nested-containers".into(),
        name: "Quantize eligible KV cache leaves inside hybrid prompt containers while preserving bounded windows and recurrent state.".into(),
        category: "caching".into(),
        buggy_code: r#"fn quantize_prompt(layers: &mut [Cache], start: usize, bits: u8) {
    for layer in layers {
        if let Cache::Leaf(kv) = layer {
            if kv.bits.is_none() && kv.sink_limit.is_none() && kv.offset >= start {
                kv.convert(bits);
            }
        }
    }
}"#.into(),
        fixed_code: r#"fn quantize(cache: &mut Cache, start: usize, bits: u8) {
    match cache {
        Cache::CacheList(children) | Cache::List(children) => {
            for child in children {
                quantize(child, start, bits);
            }
        }
        Cache::Tuple(children) => {
            for child in children.iter_mut() {
                quantize(child, start, bits);
            }
        }
        Cache::Leaf(kv) if kv.bits.is_none() && kv.sink_limit.is_none() && kv.offset >= start => {
            kv.convert(bits);
        }
        Cache::Leaf(_) | Cache::Rotating(_) | Cache::BatchRotating(_) | Cache::Recurrent(_) => {}
    }
}"#.into(),
        context_notes: Some("Grade B-. UPSTREAM: present (mlx-vlm #2941). Plan 543 R2. SUGGESTION-ONLY NotBenchable-by-domain. A flat pass silently skips global attention KV inside hybrid CacheList, list and tuple layers. Call quantize on every root in a bounded-depth cache tree. Delegate packing to the leaf converter so specialized indexer state survives. Leave rotating windows, bounded sinks, recurrent state and previously packed leaves intact. Check offset at each leaf, including the start boundary. Pin packed bytes against the model converter and check a second pass is a no-op. Measure allocator peak and time to first token on device. The Rust fixture tests traversal with toy packing only.".into()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }]
}

#[cfg(test)]
mod tests {
    #[test]
    fn nested_kv_rule_matches_exercised_walk() {
        let rules = super::entries();
        let [rule] = rules.as_slice() else {
            panic!("expected one nested KV rule")
        };
        assert!(include_str!("../fixtures/p543_nested.rs").contains(rule.fixed_code.as_str()));
    }
}
