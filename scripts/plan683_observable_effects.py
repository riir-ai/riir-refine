"""Compare actual Clippy diagnostics with two explicit manual alternatives."""
from pathlib import Path
from tempfile import TemporaryDirectory

from plan678_binding_return_brace_probe import output, replay, run

INIT = """
struct Mark(&'static str);
impl Drop for Mark {
    fn drop(&mut self) { print!("drop:{} ", self.0); }
}
struct Pair { left: Mark, right: Mark }
impl Default for Pair {
    fn default() -> Self {
        print!("default ");
        Self { left: Mark("old"), right: Mark("other") }
    }
}
fn make() -> Mark { print!("make "); Mark("new") }
fn main() {
    INIT
    println!("{} {}", p.left.0, p.right.0);
}
"""
READ = """
use std::io::{BufReader, Cursor, Read};
struct Input(Cursor<[u8; 4]>);
impl Read for Input {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(out)
    }
}
fn main() {
    let mut input = Input(Cursor::new(*b"abcd"));
    let bytes: Vec<_> = SOURCE.bytes().take(LIMIT).map(Result::unwrap).collect();
    println!("{bytes:?} {}", input.0.position());
}
"""


def compare(lint, label, original, alternative, same):
    replay(lint, label, original)
    with TemporaryDirectory(prefix="p683-") as tmp:
        src = Path(tmp) / "case.rs"
        results = []
        for source in (original, alternative):
            src.write_text(source, encoding="utf-8")
            value = output(src, src.with_suffix(".exe"))
            if value.startswith("NO BUILD"):
                raise RuntimeError(value)
            results.append(value)
        print(f"   manual pair {results!r}")
        if (results[0] == results[1]) != same:
            raise AssertionError(label)


if __name__ == "__main__":
    print(run("clippy-driver", "--version").stdout.decode().strip())
    compare("field_reassign_with_default", "observable default",
            INIT.replace("INIT", "let mut p = Pair::default(); p.left = make();"),
            INIT.replace("INIT", "let p = Pair { left: make(), ..Pair::default() };"), False)
    compare("field_reassign_with_default", "plain",
            "#[derive(Default)] struct P { x: u8, y: u8 } fn main() { let mut p = P::default(); p.x = 7; println!(\"{} {}\", p.x, p.y); }",
            "#[derive(Default)] struct P { x: u8, y: u8 } fn main() { let p = P { x: 7, ..P::default() }; println!(\"{} {}\", p.x, p.y); }", True)
    for limit in (1, 4):
        body = READ.replace("LIMIT", str(limit))
        compare("unbuffered_bytes", f"take {limit}", body.replace("SOURCE", "(&mut input)"),
                body.replace("SOURCE", "BufReader::with_capacity(4, &mut input)"), limit == 4)
