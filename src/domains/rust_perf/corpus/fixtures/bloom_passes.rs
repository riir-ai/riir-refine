// Count the commands emitted by the selected path. The callback represents
// existing pipelines. Composite, reconstruction and final draws are separate.
fn bloom(mips: &[u32], kawase_down: bool, mut full: impl FnMut(&str, u32)) {
    for &mip in mips {
        if kawase_down {
            full("kawase down", mip);
        } else {
            full("blur h", mip);
            full("blur v", mip);
        }
    }
}

#[test]
fn renderer_counts_bloom_submissions_by_path() {
    for n in [0, 1, 5, 8] {
        let levels: Vec<_> = (0..n).collect();
        let mut gaussian = Vec::new();
        let mut down = Vec::new();
        bloom(&levels, false, |pass, i| {
            gaussian.push((pass.to_owned(), i));
        });
        bloom(&levels, true, |pass, i| down.push((pass.to_owned(), i)));
        assert_eq!(gaussian.len(), 2 * levels.len());
        assert_eq!(down.len(), levels.len());
        for (i, &level) in levels.iter().enumerate() {
            assert_eq!(gaussian[2 * i], ("blur h".into(), level));
            assert_eq!(gaussian[2 * i + 1], ("blur v".into(), level));
            assert_eq!(down[i], ("kawase down".into(), level));
        }
    }
}
