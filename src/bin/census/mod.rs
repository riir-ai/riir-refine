//! Shared default population for trajectory and diagnosis reports.
mod aliases;
use std::path::PathBuf;

pub fn default_roots() -> Vec<PathBuf> {
    let mut roots = vec![std::env::current_dir().expect("cwd")];
    if let Some(parent) = roots[0].parent().map(PathBuf::from) {
        let names = aliases::load(&parent);
        for name in [
            "katgpt-rs",
            "riir-ai",
            "riir-chain",
            "riir-dapps",
            "riir-game-sdk",
            "riir-infer",
            "riir-instinct",
            "riir-kat",
            "riir-neuron-db",
            "riir-reflex",
            "riir-reflexer",
            "riir-rethink",
            "riir-train",
            "mmorpg-editor",
        ] {
            let p = parent.join(names.get(name).map_or(name, String::as_str));
            if p.join(".git").exists() {
                roots.push(p);
            }
        }
    }
    roots
}
