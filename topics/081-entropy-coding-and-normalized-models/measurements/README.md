# Two-host measurements

Frozen source: `75da91d05f5c1508afc664b5b89fe5b0c8948dc3`.
Both hosts verified its source and runner hashes before and after execution.
Final result edits affect documentation and summaries; executable inputs remain
byte-identical. The receipt names both native archives and the source archive.

Arm: `dev-dsk-ahrav-2b-7dc7bd93.us-west-2.amazon.com`, aarch64,
CPU implementer 0x41/part 0xd40/revision 1, 64 available CPUs, CPU 0 affinity,
kernel 6.12.120-145.219.amzn2023.aarch64, rustc 1.98.1.
x86: alias `xxl` resolved to `dev-dsk-ahrav-2c-32182091.us-west-2.amazon.com`,
x86_64, Intel Xeon Platinum 8488C, 192 available CPUs, CPU 0 affinity,
kernel 6.12.120-145.219.amzn2023.x86_64, rustc 1.99.0.
Both used `-O -C target-cpu=native --edition=2024`. Native target features,
full compiler identities and CPU records are retained externally. These distinct
toolchains prevent attributing host differences to architecture alone.

Each host passed five Rust contract groups, 21,845 exhaustive source blocks,
13,650 independently decoded small frames and 144 workload frames. All workload
frames are byte-identical across the hosts. Every 4,032-process campaign finished:
3,456 measured observations and 576 declared warmups. All order, position,
source, binary, frame, archive and member checks pass. `results.csv` gives median
and min/max ns/block from twelve process means. `cells.json` names every observed
lowest median and every selection or unresolved result under the fixed rule.

## Runtime selection

arm: A/A passed 35/48 cells. All-candidate selections: {'raw': 35, 'unresolved': 13}. Compressed-only selections: {'packed': 32, 'unresolved': 15, 'huffman': 1}. Observed all-candidate lowest medians: {'raw': 48}.

x86: A/A passed 10/48 cells. All-candidate selections: {'unresolved': 39, 'raw': 9}. Compressed-only selections: {'unresolved': 42, 'packed': 6}. Observed all-candidate lowest medians: {'raw': 48}.

A/A failures and unstable paired separations remain unresolved. The experiment
was not extended to obtain a winner. The only selected Huffman compressed-only
cell was Arm/4096/single/stale/encode. Its size remains larger than rANS.
Size and runtime objectives therefore produce different decisions.

For 4096 skewed symbols with a current model, Arm encode medians were raw
1.783 us (range 1.779..1.795), packed 17.843 (17.825..17.923), Huffman
21.447 (20.797..22.820), range 32.175 (31.022..32.631), and rANS
34.574 (34.449..34.718). A/A passed this cell and packed was the selected
compressed-only candidate. The matching x86 cell failed A/A; its raw observed
median was 1.449 us (1.438..2.186), with no timing selection.

## Complete frame bytes for 4096 symbols

| Distribution | Raw | Packed | Huffman | Range | rANS |
|---|---:|---:|---:|---:|---:|
| Uniform, current | 4101 | 1029 | 1041 | 1046 | 1044 |
| Skew, current | 4101 | 1029 | 578 | 234 | 233 |
| Shift, current | 4101 | 1029 | 785 | 539 | 538 |
| Single, current | 4101 | 1029 | 529 | 30 | 29 |
| Shift, stale | 4101 | 1029 | 785 | 2074 | 2073 |

Packed has the smallest frame for uniform blocks and tiny units in this matrix.
rANS has the smallest frame for the displayed skewed/current, shifted/current
and single-symbol blocks. After the shift, the stale rANS model costs 2073 bytes
versus 538 with the current whole-block model. Per-half independent models could
improve that trade further at the cost of another header; that variant is unmeasured.

These are educational four-symbol formats with deliberately common 17-byte
coded headers. A production Huffman length header, larger alphabet, adaptive
model, interleaved rANS or different probability total can change selection.
Warm repetitions dominate each process. Startup, cold cache behavior, storage,
network, allocation counts and hardware counters remain unmeasured.
Assembly contains integer division and explicit bit/byte loops; this observation
supports no architecture-specific cause for timing differences.

## Reproduce

From a clean Linux topic directory, run `sh measurements/native.sh`. It records
the environment, compiles native binaries, checks contracts and independent
vectors, then invokes the frozen Python schedule. From the workspace root:

```sh
cargo build --release -p topic-081 --examples
target/release/examples/vectors | python3 topics/081-entropy-coding-and-normalized-models/measurements/oracle.py
python3 topics/081-entropy-coding-and-normalized-models/measurements/run.py --binary target/release/examples/bench --out run081
```
