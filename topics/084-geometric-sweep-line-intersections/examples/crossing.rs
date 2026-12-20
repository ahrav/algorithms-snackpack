//! Four closed segments on [0,6]. Their heights are m*x + b.
fn main() {
    let lines = [('A', 1, 0), ('B', 0, 3), ('C', -1, 6), ('D', 0, 5)];
    let height = |i: usize, x: i32| lines[i].1 * x + lines[i].2;
    let mut status = [0, 1, 2, 3];
    status.sort_by_key(|&i| height(i, 2));
    let names = |s: &[usize]| s.iter().map(|&i| lines[i].0).collect::<String>();
    println!("before  {}", names(&status));
    let start = status.partition_point(|&i| height(i, 3) < 3);
    let end = status.partition_point(|&i| height(i, 3) <= 3);
    let block = &mut status[start..end];
    let mut pairs = Vec::new();
    for (k, &i) in block.iter().enumerate() {
        for &j in &block[k + 1..] {
            pairs.push(names(&[i, j]));
        }
    }
    println!("at P    {}", pairs.join(" "));
    assert_eq!(pairs, ["AB", "AC", "BC"]);
    block.sort_by_key(|&i| lines[i].1);
    assert_eq!(names(&status), "CBAD");
    assert_eq!(height(status[2], 5), height(status[3], 5));
    println!("after   {}   next AD at (5,5)", names(&status));
}
