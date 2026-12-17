// Plan 528 S7. Compare both directions with the original adjacency rows.
#[derive(Debug)]
struct Rows {
    starts: Vec<usize>,
    ids: Vec<usize>,
}
impl Rows {
    fn freeze(source: &[Vec<usize>]) -> Self {
        let mut starts = Vec::with_capacity(source.len() + 1);
        let mut ids = Vec::with_capacity(source.iter().map(Vec::len).sum());
        starts.push(0);
        for row in source {
            ids.extend_from_slice(row);
            starts.push(ids.len());
        }
        Self { starts, ids }
    }
    fn row(&self, id: usize) -> &[usize] {
        &self.ids[self.starts[id]..self.starts[id + 1]]
    }
}

fn main() {
    for deps in [
        vec![],
        vec![vec![]],
        vec![vec![], vec![0, 0], vec![1, 0], vec![]],
    ] {
        let mut users = vec![vec![]; deps.len()];
        for (id, row) in deps.iter().enumerate() {
            for &dep in row {
                users[dep].push(id);
            }
        }
        for rows in [&deps, &users] {
            let packed = Rows::freeze(rows);
            assert_eq!(packed.starts.len(), rows.len() + 1);
            assert_eq!(packed.starts.last(), Some(&packed.ids.len()));
            for (id, row) in rows.iter().enumerate() {
                assert_eq!(packed.row(id), row);
            }
        }
    }
}
