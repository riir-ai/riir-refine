"""Replay pinned Option fallback edits on both branches."""
from plan678_binding_return_brace_probe import replay

CUSTOM = """
#[derive(Debug)]
struct Item(u8);
impl Default for Item {
    fn default() -> Self { print!("default "); Item(0) }
}
"""
CASES = {
    "manual_unwrap_or_default": [
        ("integer", "", "Some(4u8)", "x", "0"),
        ("borrowed option", "trait Shadow { fn unwrap_or_default(self) -> u8; } impl Shadow for &Option<u8> { fn unwrap_or_default(self) -> u8 { 99 } }", "&Some(4u8)", "*x", "0"),
        ("custom default", CUSTOM, "Some(Item(4))", "x", "Item::default()"),
        ("explicit zero", CUSTOM, "Some(Item(4))", "x", "Item(0)"),
    ],
    "option_if_let_else": [
        ("integer", "", "Some(4u8)", "x + 1", "7"),
        ("side effect", "", "Some(4u8)", "x + 1", 'fallback()'),
        ("borrow", "", "Some(4u8)", "x + n", "{ n += 1; n }"),
        ("division", "", "Some(4u8)", "x + 1", "8 / n"),
        ("index", "", "Some(4u8)", "x + 1", "[1, 2, 3][n]"),
    ],
}

if __name__ == "__main__":
    for lint, cases in CASES.items():
        for name, definitions, some, hit, miss in cases:
            empty = "&None" if some.startswith("&") else "None"
            replay(lint, name, definitions + f"""
fn fallback() -> u8 {{ print!("fallback "); 7 }}
fn main() {{
    let mut n = 2;
    for opt in [{some}, {empty}] {{
        let result = if let Some(x) = opt {{ {hit} }} else {{ {miss} }};
        println!("{{result:?}}");
    }}
}}
""")
