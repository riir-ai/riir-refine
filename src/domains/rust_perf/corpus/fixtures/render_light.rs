use std::sync::Arc;

// The producer advances revision for every change, including camera origin.
// A new scene must never inherit the previous scene's revision namespace.
type Key = (u64, u64, usize);
type Grid = Arc<[[f32; 3]]>;

#[derive(Default)]
struct LightCache(Option<(Key, Grid)>);

impl LightCache {
    fn extract(&mut self, key: Key, grid: &[[f32; 3]]) -> Option<Grid> {
        let n = key.2;
        let cells = grid.get(..n.checked_mul(n)?)?;
        if let Some((saved, data)) = &self.0 {
            if *saved == key {
                return Some(Arc::clone(data));
            }
        }
        let data = Grid::from(cells);
        self.0 = Some((key, Arc::clone(&data)));
        Some(data)
    }
}

#[test]
fn renderer_reuses_only_the_same_light_snapshot() {
    let mut cache = LightCache::default();
    let key = (7, 1, 2);
    let cells = [[1.; 3]; 4];
    let first = cache.extract(key, &cells).unwrap();
    assert!(Arc::ptr_eq(&first, &cache.extract(key, &cells).unwrap()));
    assert!(cache.extract(key, &[]).is_none());
    assert!(cache.extract((7, 1, usize::MAX), &cells).is_none());
    assert_eq!(cache.extract((7, 1, 1), &cells).unwrap().len(), 1);
    cache.extract(key, &cells).unwrap();
    let moved = cache.extract((7, 2, 2), &[[2.; 3]; 4]).unwrap();
    let next = cache.extract((8, 2, 2), &cells).unwrap();
    assert_eq!(first[0], [1.; 3]);
    assert_eq!(moved[0], [2.; 3]);
    assert_eq!(next[0], [1.; 3]);
}
