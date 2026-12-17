# Measurement evidence

The fixed protocol is [BENCHMARK.md](../BENCHMARK.md). Source and executable
inputs will be frozen in the first topic commit before the two-host campaign.
The result commit will retain compact summaries and an external archive receipt.

Reproduce on Linux from a clean topic source directory:

```sh
sh measurements/native.sh
```

The script uses rustc, Python 3 and taskset. It records identities, runs the
Rust contract checks and independent Python vector decoder, then executes the
fixed balanced process schedule. Run it in a fresh directory because it
preserves `native-build` and refuses to overwrite a campaign.
