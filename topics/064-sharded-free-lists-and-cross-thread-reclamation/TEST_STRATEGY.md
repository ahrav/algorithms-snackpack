# Test strategy and invariant audit

The ownership model is checked against a single-slot oracle using visibility,
a pending flag, and an independent sequence of accepted allocations. It
enumerates 32,768 sequences of five events. A stale lifetime can pass a check
that looks only at slot ID. A return-before-collection path can expose a free
slot too early. An owner check that uses only worker ID can authorize a
previous epoch after transfer back to that worker.

A separate threaded test races 32 returns and a transfer. It compares the
collected slots to the full expected ID set and attempts duplicate returns
before reuse. Cross-page tests use the same worker, slot, epoch and generation
on two pages and require identity checks to reject the foreign token.

For every candidate and workload, the untimed benchmark process sorts sets
after each round and checks them against the declared contiguous page
ranges. The runner independently checks publication counts against route
arithmetic. Scheduling stress and the finite oracle check their declared
traces. The mutex contract supplies the ordering argument.
