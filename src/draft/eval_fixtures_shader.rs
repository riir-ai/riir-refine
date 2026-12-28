//! Issue 134 T3 re-arm — `shader_perf` domain eval fixtures (hand-authored
//! variants of the 8 corpus anti-patterns; the `eval_fixtures_perf`
//! convention — variant function/identifier names, canonical WGSL shapes,
//! one span per rule).
//!
//! Pure data; consumed by `super::retrieval_eval` under the
//! `latent_retrieval` feature.

// Uniform `r#"..."#` raw-string style is deliberate for fixture data.
#![allow(clippy::needless_raw_string_hashes)]

/// (`rule_id`, `span_code`) — one span per rule; each genuinely instantiates
/// the rule's anti-pattern (semantic label, authored against the corpus entry).
pub const SHADER_SPANS: &[(&str, &str)] = &[
    (
        "unbounded-render-loop-guard",
        r#"@fragment
fn trace_rays(coord: vec2<f32>) -> vec4<f32> {
  loop {
    let hit = probe_scene(coord);
    if (hit.w < 0.0005) { }
    coord = coord + vec2<f32>(0.0, 0.02);
  }
  return vec4<f32>(coord, 0.0, 1.0);
}
"#,
    ),
    (
        "loop-carried-sample-to-explicit-lod",
        r#"@fragment
fn bloom(src: texture_2d<f32>, samp: sampler, base: vec2<f32>) -> vec4<f32> {
  var sum = vec4<f32>(0.0);
  var n = 0u;
  loop {
    n = n + 1u;
    if (n >= 48u) { break; }
    let drift = f32(n) * 0.004;
    sum = sum + textureSample(src, samp, base + vec2<f32>(drift, 0.0));
  }
  return sum / 48.0;
}
"#,
    ),
    (
        "branch-divergent-sample-select",
        r#"@fragment
fn sharpen(map: texture_2d<f32>, samp: sampler, base: vec2<f32>, strength: f32) -> vec4<f32> {
  if (strength > 0.25) {
    return textureSample(map, samp, base * 2.0);
  } else {
    return vec4<f32>(strength, strength, strength, 1.0);
  }
}
"#,
    ),
    (
        "const-fold-loop-bound",
        r#"var<uniform> cfg : Cfg;
@fragment
fn blur_taps(coord: vec2<f32>) -> vec4<f32> {
  var total = vec4<f32>(0.0);
  for (var i = 0; i < cfg.taps; i++) {
    total = total + gather(coord, i);
  }
  return total;
}
"#,
    ),
    (
        "fragment-sample-budget-annotation",
        r#"@fragment
fn blend_layers(l0: texture_2d<f32>, l1: texture_2d<f32>, l2: texture_2d<f32>, samp: sampler, coord: vec2<f32>) -> vec4<f32> {
  let one = textureSample(l0, samp, coord);
  let two = textureSample(l1, samp, coord);
  let three = textureSample(l2, samp, coord);
  let four = textureSample(l1, samp, coord * 2.0);
  let five = textureSample(l2, samp, coord * 4.0);
  let six = textureSample(l0, samp, coord * 8.0);
  let seven = textureSample(l1, samp, coord * 16.0);
  let eight = textureSample(l2, samp, coord * 32.0);
  let nine = textureSample(l0, samp, coord * 64.0);
  let ten = textureSample(l1, samp, coord * 128.0);
  return one * 0.3 + two * 0.2 + three * 0.1 + four * 0.1 + five * 0.08
       + six * 0.07 + seven * 0.05 + eight * 0.04 + nine * 0.03 + ten * 0.02;
}
"#,
    ),
    (
        "vertex-stage-texture-fetch-annotation",
        r#"@vertex
fn elevate(terrain: texture_2d<f32>, samp: sampler, base: vec3<f32>, coord: vec2<f32>) -> vec3<f32> {
  let h = textureSampleLevel(terrain, samp, coord, 0.0).r;
  let corner = textureLoad(terrain, vec2<i32>(0), 0).r;
  return base + vec3<f32>(0.0, h + corner, 0.0);
}
"#,
    ),
    (
        "derivative-in-nonuniform-flow",
        r#"@fragment
fn rim(normal: vec3<f32>, mask: f32) -> f32 {
  var width = 0.0;
  if (mask > 0.2) {
    width = fwidth(normal.x);
  } else {
    width = 0.5 * dpdy(normal.y);
  }
  return width;
}
"#,
    ),
    (
        "invariant-recompute-to-varying",
        r#"@vertex
fn vs_main(coord: vec2<f32>) -> FOut {
  var o: FOut;
  o.uv = coord;
  o.pos = vec4<f32>(coord * 2.0 - 1.0, 0.0, 1.0);
  return o;
}
// @fragment — recomputes the SAME hemispheric normal per fragment:
fn fs_main(v: FOut) -> @location(0) vec4<f32> {
  let nz = sqrt(1.0 - v.uv.x * v.uv.x - v.uv.y * v.uv.y);
  let n = vec3<f32>(v.uv.x, v.uv.y, nz);
  return vec4<f32>(n * 0.5 + 0.5, 1.0);
}
"#,
    ),
    // ── Batch 450 remainder (Plan 437 / Research 470 R2–R8) ────────────
    (
        "fragment-local-array-spill-top-k-recompute",
        r#"@fragment
fn site_scan(p: vec3<f32>) -> f32 {
  var sites: array<vec3<f32>, 27>;
  var keys: array<f32, 27>;
  var n = 0u;
  for (var l = 0; l < 3; l++) {
    for (var k = -1; k <= 1; k++) {
      for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
          let site = cell_site(vec3<f32>(f32(i), f32(j), f32(k)), l);
          sites[n] = site;
          keys[n] = distance(p, site);
          n = n + 1u;
        }
      }
    }
  }
  var best = 1e9;
  for (var i = 0u; i < 27u; i++) { best = min(best, keys[i]); }
  return best;
}
"#,
    ),
    (
        "exact-lower-bound-prune-includes-blend-radius",
        r#"@fragment
fn smooth_field(p: vec3<f32>) -> f32 {
  var md = 1e9;
  for (var i = 0; i < 27; i++) {
    let d = cell_distance(p, i);
    if (d > 1.0) { continue; }
    md = min(md, d);
  }
  return md;
}
"#,
    ),
    (
        "squared-distance-compare-sign-guard",
        r#"@fragment
fn cull_check(v: vec3<f32>, thr: f32) -> bool {
  return dot(v, v) > thr * thr;
}
"#,
    ),
    (
        "volume-march-analytical-span-bound",
        r#"@fragment
fn fog_march(o: vec3<f32>, d: vec3<f32>) -> vec4<f32> {
  var acc = vec4<f32>(0.0);
  for (var i = 0; i < 64; i++) {
    let t = f32(i) * 0.05;
    acc = acc + vec4<f32>(fog_density(o + d * t), 0.0, 0.0, 1.0) * 0.05;
  }
  return acc;
}
"#,
    ),
    (
        "distance-only-query-split-from-attribute-path",
        r#"@fragment
fn march_with_attrs(p0: vec3<f32>, dir: vec3<f32>) -> vec4<f32> {
  var p = p0;
  for (var i = 0; i < 48; i++) {
    let d = field_distance(p);
    let n = field_normal(p);
    let uv = field_uv(p);
    if (d < 0.001) { return palette(uv, n); }
    p = p + dir * d;
  }
  return vec4<f32>(0.0);
}
"#,
    ),
    (
        "sdf-numeric-step-and-normal-scaling",
        r#"@fragment
fn tetra_normal(p: vec3<f32>, e: f32) -> vec3<f32> {
  let k = vec2<f32>(1.0, -1.0);
  let n = normalize(
    k.xyy * map(p + k.xyy * e * e) +
    k.yyx * map(p + k.yyx * e * e) +
    k.xyx * map(p + k.xyx * e * e) +
    k.yxx * map(p + k.yxx * e * e));
  return n;
}
fn step_len(d: f32) -> f32 {
  return clamp(d * 0.9, 0.05, 1.0);
}
"#,
    ),
    // ── Batch 626a (Plan 635 T2 / Research 639 wave-2) ────────────────
    (
        "px-fade-detail-keep",
        r#"@fragment
fn shade_bark(p: vec3<f32>, px: f32) -> vec4<f32> {
  var c = base(p);
  // grain at 0.0009 m width, flecks at 0.0004 m — every pixel pays both,
  // and below one px the oscillations alias into shimmer.
  let grain = noise(p * 1200.0);
  c *= 1.0 + 0.09 * grain;
  let flecks = noise(p * 3000.0);
  c = mix(c, highlight(), 0.4 * flecks);
  return vec4<f32>(c, 1.0);
}
"#,
    ),
    (
        "variance-absorbed-roughness-mip",
        r#"@fragment
fn mip_halve(v: Corner) -> Out {
  let at = vec2i(v.at.xy) * 2;
  var rough = 0.0;
  var slope = vec2f(0.0);
  for (var k = 0; k < 4; k++) {
    let q = at + vec2i(k & 1, k >> 1u);
    rough += textureLoad(rest, q, 0).x * 0.25;
    let n = textureLoad(norm, q, 0).xy * 2.0 - 1.0;
    slope += -n * 0.25;
  }
  // plain means: the sub-texel slope variance mass is dropped — the
  // coarse level shades sharper than the geometry it represents.
  return Out(rough, slope);
}
"#,
    ),
    (
        "dilation-invariant-feature-coordinate",
        r#"fn feature_radius(pupil_edge: f32, iris_radius: f32) -> f32 {
  // keyed to ABSOLUTE radius: dilation rescales the picture around it
  // (or forces a per-state re-bake of the whole map set).
  0.3 * iris_radius
}
fn sample_map(r: f32, pupil_edge: f32, iris_radius: f32) -> f32 {
  let u = r / iris_radius;
  tex_sample(u)
}
"#,
    ),
    (
        "cdlod-zero-crack-border-morph",
        r#"@vertex
fn vs_patch(local_grid: vec2<f32>, tile: Tile) -> VsOut {
  let d_fine = tile.size / tile.grid_n;
  let raw_xz = tile.origin + local_grid * d_fine;
  // every vertex displaced at the SAME fine lod — the coarse neighbor
  // samples only its own (sparser) vertices: T-junction cracks at the border.
  let disp = sample_disp(raw_xz, d_fine);
  return place(raw_xz + disp);
}
"#,
    ),
];
