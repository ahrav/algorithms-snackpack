//! Small exact check for overlapping sparse-table windows.
fn main() {
    let a = [7, 2, 6, 2, 5, 4];
    let mut row = (0..a.len()).collect::<Vec<_>>();
    let mut half = 1;
    while 2 * half <= 4 {
        row = (0..=a.len() - 2 * half)
            .map(|i| {
                let (x, y) = (row[i], row[i + half]);
                if (a[x], x) <= (a[y], y) { x } else { y }
            })
            .collect();
        half *= 2;
    }
    let (left, right) = (row[0], row[1]); // [0,4), [1,5)
    let best = [(a[left], left), (a[right], right)]
        .into_iter()
        .min()
        .unwrap();
    assert_eq!(best, (2, 1));
    assert_eq!(Some(best.1), (0..5).min_by_key(|&i| (a[i], i)));
    println!(
        "windows pick {left} and {right}; [0,5) picks {} at {}",
        best.0, best.1
    );
}
