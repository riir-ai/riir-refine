"""Replay the merged Bench 094 constant emptiness and pattern candidates."""
from plan678_binding_return_brace_probe import replay, run


if __name__ == "__main__":
    print(run("clippy-driver", "--version").stdout.decode().strip())
    for name, value in [("empty", '""'), ("nonempty", '"a"')]:
        replay("const_is_empty", name, """
const S: &str = VALUE;
fn main() { let empty = S.is_empty(); println!("{empty}"); }
""".replace("VALUE", value))
    replay("const_is_empty", "assertion", """
const S: &str = "text";
fn main() { assert!(!S.is_empty()); println!("ok"); }
""")
    replay("const_is_empty", "literal condition", """
fn main() { if "text".is_empty() { println!("empty"); } else { println!("full"); } }
""")
    replay("const_is_empty", "effectful trait", """
struct Flag;
trait Check { fn is_empty(&self) -> bool; }
impl Check for Flag { fn is_empty(&self) -> bool { print!("check "); false } }
const FLAG: Flag = Flag;
fn main() { let empty = FLAG.is_empty(); println!("{empty}"); }
""")
    for pat in ["v @ _", "ref v @ _", "mut v @ _"]:
        replay("redundant_pattern", pat, """
fn main() {
    let value = Some(String::from("ok"));
    if let Some(PAT) = value { println!("{v}"); }
}
""".replace("PAT", pat))
