# General graph matching and blossom contraction

Choose the most disjoint allowed pairs. A greedy matching can be maximal
because every extra edge touches a chosen vertex. A maximum matching also
rules out improvements that replace earlier choices.

## Contract

Supply an undirected edge list on consecutive indices starting at zero,
at most 64 vertices. The first out-of-domain edge or loop fails. Repeated
and reversed edges are legal. Return any largest matching with symmetric
partners and its size. Pair order, a canonical optimum, weights and
dynamic updates fall outside the contract.

## Two contractions and one augmentation

Take 12 and 34 first in the list 12, 34, 01, 02, 13, 14, 35. Free vertex
0 cannot pair directly with free vertex 5. Reaching 1 via 01 requires
following its partner next. Going via 02 then 21 lets 1 take an unused
edge instead. Marking 1 permanently odd loses this route.

An unused edge joining two distinct even representatives of the same
alternating tree closes an odd cycle. Its nearest common ancestor is
the base. Only the base may have an outside partner. Contract 012 to B,
then B34 to C. Keep the endpoints of C5 (35) and B4 (14). Restore the
even route from each base to the exit. C5 expands to B435, then 021435.
Flip 02, 21, 14, 43, 35. The three new pairs cover all six vertices.
Taking 01 then 14 would put two unused edges together.

[Edmonds, theorem 4.12](https://doi.org/10.4153/CJM-1965-045-4)
preserves whether this matching is maximum. An arbitrary
odd cycle alone does not justify shrinking. Search::mark redirects
parents across the closing edge. Search::shrink maps every old member
through its current base and schedules newly even vertices. Walking
parents and old partners lifts nested cycles without materializing a
second graph. Save the old partner before overwriting it.

[Berge's criterion](https://doi.org/10.1073/pnas.43.9.842) follows by
comparing matchings after removing shared edges. Alternating cycles
balance. A larger matching contributes an extra edge on some path
between free ends. Each successful search gains one pair. A failed free
root cannot later gain an augmenting path while still free. Otherwise
combine the later successful augmentations, then that path, and compare
with the earlier matching. In the difference the root is a newly
matched endpoint, and no previously matched endpoint became free.
Its component would have augmented the earlier matching too.

## Choice and costs

- Exhaustive branching leaves the first undecided vertex free or pairs
  it with each available neighbor. The six-vertex example starts with
  three choices and makes 53 calls. Repeated edges repeat branches.
  Use it on tiny inputs as a check.
- Empty searches from scratch. Seed first accepts disjoint pairs while
  constructing the adjacency masks. Use Seed for repeated solves here.
  Reversing the same seven edges makes its initial matching perfect.
  Check first-call costs separately. See [measurements](measurements/README.md).
- For a verified two-sided graph, consider a bipartite solver. A triangle
  cannot be split across two sides. Duplicating vertices can authorize
  two uses of one original vertex.

With n vertices and m input edges, construction takes O(m) plus fixed
initialization. Each root scans at most twice the distinct edge count
(14 here). Each contraction absorbs at least two representatives and
takes O(n) time. Two base scans here visit 12 entries. At most n root
searches give O(m + n³) time on this bounded representation. Adjacency
takes 64 words, and each partner, base or parent table has 64 slots.
Wider inputs need a different representation. Enumeration uses at most
n recursive levels and has superpolynomial worst-case time.

## Run from the workspace root

```sh
cargo run -p topic-095 --example pairs
cargo test -p topic-095
binary=$(cargo build --release -p topic-095 --bench replay --message-format=json |
  python3 -c 'import json,sys; print(next(r["executable"] for r in map(json.loads,sys.stdin) if r.get("executable")))')
"$binary" 6 nested Seed 1024
```

Expect pairs (0,2), (1,4), (3,5), two contractions and one nested
contraction. Run the built executable directly. Cargo bench adds an extra
flag to the four arguments expected by the native runner. The benchmark prints pair count, calls, visits, contractions,
nested contractions, first nanoseconds and batch nanoseconds.
