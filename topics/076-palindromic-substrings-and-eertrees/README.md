# Palindromic substrings, Manacher radii, and eertrees

Count intervals when positions matter. Count distinct contents when the
same bytes at another position should contribute nothing new.

Use nonempty contiguous byte ranges, allow overlaps and break longest
ties by earliest start. Return a half-open interval. Empty input gives
`0..0`, zero occurrences and an empty prefix vector. The counter uses
u128. Choose a text unit and normalization before indexing human text.

In `ababaabbacb` the longest answer is `0..5`. Its middle byte has
three nested odd intervals. The gap before offset five has two even
intervals, `aa` and `baab`. The full string has 19 occurrences and
10 distinct values. Appending the last byte adds one occurrence of b.
The distinct count stays ten.

| Need | Method | Cost and limitation |
|---|---|---|
| Small independent check | Reverse every interval and deduplicate slices | Cubic byte tests in the worst case, plus set work |
| One summary, few matches | Expand every byte and gap | Constant extra space, work proportional to bytes plus occurrences |
| Static summary or repeated interval tests | Manacher radii | Linear work and storage, shared values still occur at multiple centers |
| Distinct prefix counts, simple baseline | Test suffixes and insert owned values | Quadratic suffix visits plus byte tests, copying and ordered comparisons |
| Online distinct counts | Eertree | Linear total link work for appends, alphabet-dependent transitions, retained text |

## Derivation

An odd radius includes the center. Radius three gives length five.
An even radius counts pairs. Radius two gives length four. Sum the
radii to count occurrences. At each parity keep the rightmost verified
interval. Clip the reflected radius at its end before expanding. Each
successful new pair moves the right boundary, and each center can fail
once. For interval membership compare the required radius with the entry
at its center. Listing all intervals can still take quadratic time.

A tree edge wraps a palindrome in equal bytes. A suffix link points to
its longest shorter palindromic suffix. The empty root starts pairs and
the virtual negative-length root starts single bytes. Append a byte by
finding the longest suffix it can wrap, following links on failure.
Every shorter palindromic suffix of the result is also its prefix and
occurred earlier. Only one new node is possible. Its link target exists.
Cache the number of positive nodes on the suffix chain to count all
occurrences ending here in one addition.

Each failed link step moves the suffix start right. Appending a byte
can move it left by one. Apply that bound to both the longest and
second-longest suffix searches. A single append can still scan a long
chain. Our unsorted sibling lists can inspect up to 256 edges per lookup.
The tree stores a copy of earlier bytes. Edits, eviction and worst-case
per-append deadlines need different contracts.

## Run from this directory

```sh
cargo run --example prefixes
cargo test --test contracts
bash measurements/replay.sh "$(mktemp -d)/results"
```

Expected example output is `0..5 19 [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10]`.
See the [protocol](BENCHMARK.md), [measurements](measurements/README.md)
and [test audit](TEST_STRATEGY.md).

## Sources

- [Manacher's initial-palindrome algorithm](https://doi.org/10.1145/321892.321896)
  and the [all-centers radius formulation](https://www-igm.univ-mlv.fr/~mac/REC/text-algorithms.pdf#page=186).
- [Rubinchik and Shur, EERTREE, sections 2 and 3](https://arxiv.org/pdf/1506.04862).
