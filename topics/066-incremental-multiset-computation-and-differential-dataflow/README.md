# Incremental multiset computation and differential dataflow

Count matching pairs between two changing bags of account rows. A bag keeps
duplicate rows. The count at one key is the product of the two multiplicities.
Sum those products for the query result.

## Contract and example

The input is a dense array of paired counts and a sequence of completed
logical batches. One record can change both sides. Input key indexes must be
valid, completed counts nonnegative, and all intermediate arithmetic within
signed 64-bit bounds. Intermediate weights may be negative within a batch.
Callers supply the batch boundary and ensure each delivery takes effect once.
The result is one aggregate per completed batch.

A begins with two left and three right rows. B has one left and zero right.
The initial count is 6. Add two left and remove one right at A. The new
count is 8. Remove the remaining two right rows and the count becomes 0.

With old counts `L` and `R` and changes `a` and `b`, the change is
`a*R + L*b + a*b`. Here that is `6 - 2 - 2 = 2`. Applying the left
change first gives `a*R + (L+a)*b = 6 - 4 = 2`.

## Candidate costs

Let K be the number of key slots, U the raw updates, and D the keys with
nonzero net change. The example has K=2, U=3 for unit records, and D=1.

| Method | Work per batch | Use when |
|---|---|---|
| Rebuild | O(U+K). Apply U records then scan K counts. | You need a simple baseline or the batch is dense. |
| Raw | O(U). Process each record against the current opposite count. | Changes are sparse and repeated work is cheap. |
| Consolidated | O(U log U) worst-case sorting plus a linear fold and D product differences. O(U) reusable scratch. | Combining records saves enough state updates or downstream output work to pay for grouping. |

A count can aggregate by key. A row-producing join also pays to produce
each requested pair. Deletion-aware minima and distinct counts need their own
support state. See [measured selections](measurements/README.md) and the
[predeclared design](BENCHMARK.md).

## Logical time and history

Updates carry a record, time and signed multiplicity. A snapshot includes
updates at times at or before its query time. Consolidate equal records at
equal times. Cancellation across times can remove a required historical
answer.

An arrangement indexes timestamped changes by lookup keys. Sharing one trace
across consumers saves duplicate indexes. Each consumer's retained history
can hold back logical compaction. Physical merging consolidates storage
batches while logical compaction relinquishes historical distinctions.

The progress frontier contains the minimal times that can still occur.
A time is complete when no frontier entry is at or before it. With
componentwise order, frontier {(1,3),(2,0)} leaves (2,1) open and makes
(1,2) complete. Frontier equality stays open.

The crate implements that check and scalar compaction. Moving updates below
time 2 to time 2 preserves snapshots at or above 2. In the example, A's
left updates +2 at time 0 and +2 at time 1 become +4 at 2. The code uses
one local count state and includes two small history helpers. Deploying
iterative dataflow also requires progress tracking through feedback and an
operator contract for alternate support and recursive deletions.

## Run

```bash
cargo test -p incremental-multiset
cargo run -p incremental-multiset --example witness
cargo bench -p incremental-multiset --bench replay -- raw sparse
```

The witness prints `6, 8, 0`. A replay prints setup nanoseconds, replay
nanoseconds and the 64 completed counts.

- [Differential Dataflow](https://www.cidrdb.org/cidr2013/Papers/CIDR13_Paper111.pdf)
- [Shared Arrangements](https://www.vldb.org/pvldb/vol13/p1793-mcsherry.pdf)
- [DBToaster](https://www.vldb.org/pvldb/vol5/p968_yanifahmad_vldb2012.pdf)
