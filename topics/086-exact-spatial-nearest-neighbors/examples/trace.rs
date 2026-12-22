//! One manual traversal, with explicit stable row IDs.
fn main() {
    let groups = [
        (0, [(8, -1_i32, 0_i32), (9, 0, 3)]),
        (3, [(2, 3, 0), (7, 4, 1)]),
        (6, [(5, 6, 0), (6, 7, 1)]),
    ];
    for wrong in [false, true] {
        let mut best = Vec::<(u32, u8)>::new();
        for (bound, rows) in groups {
            let skip = best.len() == 2 && (bound > best[1].0 || (wrong && bound == best[1].0));
            if !skip {
                for (id, x, y) in rows {
                    best.push((x.unsigned_abs() + y.unsigned_abs(), id));
                    best.sort_unstable();
                    best.truncate(2);
                }
            }
            println!("bound {bound}  skip {skip}  {best:?}");
        }
        assert_eq!(best, [(1, 8), (3, if wrong { 9 } else { 2 })]);
    }
}
