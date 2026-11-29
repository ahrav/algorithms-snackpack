# Benchmark decision

Benchmark: true. Compare policy CPU time and trace hits at equal entry
capacity. The first three variants share an LRU queue. The fourth changes the
resident organization to implement a fixed recency window and segmented LRU
main. The unaged variant isolates the effect of resetting the sketch.

Each workload uses four policy processes per block, with the balanced orders
`ABDC, BCAD, CDBA, DACB` repeated twice. Two fresh LRU processes after each
block measure same-policy variation. One disposable run per policy precedes
the eight blocks. Each process independently replays its declared warm prefix
before the timed segment. Cold cases use an empty prefix. Linux pins the
campaign to the lowest permitted logical CPU. The fixed stop is eight
complete blocks per case.

The timed interval starts with preloaded keys and a cache seeded by the warm
prefix. It includes lookup, queue updates, frequency updates, periodic reset,
admission decisions and hit accumulation. Construction, warm prefix and
teardown have separate clocks. Startup, text parsing and output are outside
the measured policy interval. No payload or backing service is simulated.

Select the lowest median cost only if it beats every other policy by a median
paired ratio below 0.97 and wins at least seven of eight paired blocks per
comparison. Keep other outcomes unresolved and retain the A/A control spread.
Report observed medians and ranges, with A/A spread as a diagnostic. The
second objective adds an assumed 1,000 ns per miss to each replay value. It is
a cost model, not a backing-store benchmark. Allocation counts are derived
from queue and row construction. Disassembly records the linked image and
supports code inspection without claiming a hardware cause for timings.
