//! Native reader for the optional workspace mapping used by katgpt-rs/scripts/repo_alias.py.
//! Never execute sibling code or print private mapping rows.
use std::{collections::BTreeMap, fs, io, path::Path};

pub type Aliases = BTreeMap<String, String>;

fn basename(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with(['.', '-'])
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}

fn parse(text: &str) -> Result<Aliases, usize> {
    let mut names = Aliases::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (disk, contract) = line.split_once('=').ok_or(i + 1)?;
        let (disk, contract) = (disk.trim(), contract.trim());
        if !basename(disk)
            || !basename(contract)
            || names.contains_key(contract)
            || names.values().any(|v| v == disk)
        {
            return Err(i + 1);
        }
        names.insert(contract.to_owned(), disk.to_owned());
    }
    Ok(names)
}

pub fn load(workspace: &Path) -> Aliases {
    let path = workspace.join("katgpt-rs/scripts/repo_alias.local.txt");
    match fs::read_to_string(path) {
        Ok(s) => {
            parse(&s).unwrap_or_else(|line| panic!("invalid workspace mapping on line {line}"))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            eprintln!("No local repository aliases found. Using contract names only.");
            Aliases::new()
        }
        Err(e) => panic!("cannot read workspace mappings ({})", e.kind()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_from_contract_to_disk() {
        let names = parse("# local\r\n\n _local.dir-1 = mmorpg-editor\r\n").unwrap();
        assert_eq!(names["mmorpg-editor"], "_local.dir-1");
        assert!(parse("").unwrap().is_empty());
    }
    #[test]
    fn rejects_invalid_or_duplicate_basenames() {
        for row in [
            "a",
            "a=c",
            "b=role",
            "a=role",
            "=x",
            "b=",
            "../b=x",
            "b=..",
            "b=c=d",
            "b=c d",
            "-b=c",
            "b=/dir",
            "C:\\tmp=x",
            "b=ñ",
        ] {
            assert_eq!(parse(&format!("a=role\n{row}")), Err(2));
        }
    }
}
