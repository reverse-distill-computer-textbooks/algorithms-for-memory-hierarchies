# Python and Rust labs

One pair of dependency-free demos per chapter. Run all 16 with no argument, or supply one or more chapter numbers. From the repository root, use Python 3.10+ and Rust 1.85+:

```bash
python3 labs/hierarchy.py
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml
python3 labs/hierarchy.py 8 9
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml -- 8 9
python3 -m unittest discover -s tests -v
cargo test --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

| Chapters | Experiments |
| --- | --- |
| 1–4 | Block fills; static leaves and range reads; run generation and merge transfers; layered graph traversal |
| 5–8 | Borůvka-style contraction; closed-interval sweep; suffix-array prefix interval; conflict misses |
| 9–12 | Recursive transpose trace; blocked integer multiplication; bounded tree search; device striping |
| 13–16 | Extent mapping; join page-cost estimates; bytes across sockets; splitter partitioning and skew |

The file and cache exercises simulate transfers or count mapped blocks; they do not benchmark disk, CPU, memory or network throughput. The sort lab models whole-pass I/O while retaining small arrays in RAM. The graph exercise scans a sorted edge list and keeps frontier and visited state in memory; it is not a disk-based merge-join implementation. The tree leaves hold unique sorted integers, the geometry exercises use closed intervals, and the text examples use ASCII so Python offsets equal Rust byte offsets. The simple CPU models do not simulate TLB page walks or dirty cache writebacks. Partitioning and cross-socket accounting are sequential experiments, not parallel performance measurements.

[Python source](./hierarchy.py) · [Rust source](./rust/src/lib.rs)
