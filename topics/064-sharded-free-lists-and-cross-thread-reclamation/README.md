# Sharded free lists and cross-thread reclamation

A free slot can enter a page inbox before it becomes available to allocate.
The worker that ends the object's lifetime may differ from the page owner.
The inbox belongs to the page, including when ownership changes.

## Contract

Each page has one current owner and one epoch. A slot is on the reusable list,
live for one generation, or queued for collection. A local release makes the
slot reusable immediately. A remote release enters the inbox. Collection moves
every queued slot to the reusable list once. Transfers fence the old owner
while keeping live handles and the inbox valid. Both tokens include page
identity. The caller supplies the actual worker identity. A mutex protects
the model's state and provides the order for concurrent operations.

The timing harness uses fixed owners and preallocated integer slot pools.
It compares one global mutex over page lists, private per-owner lists plus
one remote publication per return, and the same sharding with up to 16 IDs
per destination publication. Each worker flushes the tail of each group.
Each owner collects before the next round. Threads that stop serving a page
need a transfer or abandonment policy in a production design.

A group with 24 returns needs 24 inbox acquisitions when direct and two when
batched at 16. Each approach still moves 24 IDs. A sender that waits for a full
batch can hold 15 IDs per destination at that capacity. Bound the time to
publication and drain separately when reuse latency matters.

## Try it

```sh
cargo test -p sharded-free-lists
cargo run -p sharded-free-lists --example handoff
cargo bench -p sharded-free-lists --bench returns -- hot batch
python3 topics/064-sharded-free-lists-and-cross-thread-reclamation/measurements/run.py
```

The example returns slot 7 remotely, transfers the page, rejects the old owner,
and collects once. Reallocation changes the slot lifetime. The timing runner
writes the result directory to stdout. See [BENCHMARK.md](BENCHMARK.md) for
the fixed process schedule and [measurements](measurements/README.md) for the
measured choices.

Use the shared mutex as a baseline. Compare sharding for local traffic and
batching for large destination groups. Measure reuse passes, lock coordination
and retained slots before carrying a fixed-pool result to an allocator.

## Primary sources

- [Mimalloc: Free List Sharding in Action](https://www.microsoft.com/en-us/research/wp-content/uploads/2019/06/mimalloc-tr-v1.pdf)
- [snmalloc: A Message Passing Allocator](https://raw.githubusercontent.com/microsoft/snmalloc/master/snmalloc.pdf)
- [TCMalloc design](https://google.github.io/tcmalloc/design.html)
