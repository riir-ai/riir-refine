use super::*;

#[test]
fn a_loose_file_is_its_own_root() {
    let file = std::env::temp_dir().join(format!("i320_loose_{}.rs", std::process::id()));
    std::fs::write(&file, "pub struct W;\n").unwrap();
    assert_eq!(candidate_roots(&file), vec![file.clone()]);
    std::fs::remove_file(&file).unwrap();
}
