//! Deterministic models. Counts refer to the model, not measured performance.
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

pub fn misses(
    trace: impl IntoIterator<Item = usize>,
    block: usize,
    sets: usize,
    ways: usize,
) -> usize {
    let mut cache = vec![Vec::new(); sets];
    let mut count = 0;
    for address in trace {
        let line = address / block;
        let group = &mut cache[line % sets];
        if let Some(i) = group.iter().position(|&tag| tag == line) {
            group.remove(i);
        } else {
            count += 1;
            if group.len() == ways {
                group.remove(0);
            }
        }
        group.push(line);
    }
    count
}

pub fn leaf_range(leaves: &[&[i32]], low: i32, high: i32) -> Vec<i32> {
    if leaves.is_empty() || low > high {
        return Vec::new();
    }
    let start = leaves[1..].partition_point(|leaf| leaf[0] <= low);
    leaves[start..]
        .iter()
        .flat_map(|leaf| leaf.iter().copied())
        .skip_while(|&x| x < low)
        .take_while(|&x| x <= high)
        .collect()
}

pub fn external_sort(
    values: &[i32],
    run_size: usize,
    block: usize,
    fan_in: usize,
) -> (Vec<i32>, usize) {
    assert!(block > 0 && run_size % block == 0 && fan_in >= 2 && (fan_in + 1) * block <= run_size);
    let mut runs: Vec<_> = values
        .chunks(run_size)
        .map(|v| {
            let mut run = v.to_vec();
            run.sort_unstable();
            run
        })
        .collect();
    let pages = |runs: &[Vec<i32>]| runs.iter().map(|r| r.len().div_ceil(block)).sum::<usize>();
    let mut transfers = pages(&runs) * 2;
    while runs.len() > 1 {
        let mut merged = Vec::new();
        for group in runs.chunks(fan_in) {
            let mut heads = BinaryHeap::new();
            for (i, run) in group.iter().enumerate() {
                heads.push(Reverse((run[0], i, 0)));
            }
            let mut out = Vec::new();
            while let Some(Reverse((x, i, j))) = heads.pop() {
                out.push(x);
                if let Some(&next) = group[i].get(j + 1) {
                    heads.push(Reverse((next, i, j + 1)));
                }
            }
            merged.push(out);
        }
        transfers += pages(&runs) + pages(&merged);
        runs = merged;
    }
    (runs.pop().unwrap_or_default(), transfers)
}

pub fn bfs(size: usize, edges: &[(usize, usize)], start: usize) -> Vec<i32> {
    let mut depth = 0;
    let mut levels = vec![-1; size];
    levels[start] = 0;
    let mut frontier = BTreeSet::from([start]);
    let mut ordered = edges.to_vec();
    ordered.sort_unstable();
    while !frontier.is_empty() {
        let following: BTreeSet<_> = ordered
            .iter()
            .filter_map(|&(u, v)| (frontier.contains(&u) && levels[v] < 0).then_some(v))
            .collect();
        depth += 1;
        for &v in &following {
            levels[v] = depth;
        }
        frontier = following;
    }
    levels
}

fn root(parent: &[usize], mut x: usize) -> usize {
    while parent[x] != x {
        x = parent[x];
    }
    x
}

pub fn forest_weight(size: usize, edges: &[(i32, usize, usize)]) -> i32 {
    let mut parent: Vec<_> = (0..size).collect();
    let mut total = 0;
    loop {
        let mut best = BTreeMap::new();
        for &(w, u, v) in edges {
            let (a, b) = (root(&parent, u), root(&parent, v));
            let edge = (w, u, v);
            if a != b {
                for c in [a, b] {
                    let e = best.entry(c).or_insert(edge);
                    *e = (*e).min(edge);
                }
            }
        }
        if best.is_empty() {
            return total;
        }
        for (w, u, v) in best.into_values().collect::<BTreeSet<_>>() {
            let (a, b) = (root(&parent, u), root(&parent, v));
            if a != b {
                parent[b] = a;
                total += w;
            }
        }
    }
}

pub fn intersections(h: &[(i32, i32, i32)], v: &[(i32, i32, i32)]) -> Vec<usize> {
    let mut events = Vec::new();
    for (i, &(x0, x1, _)) in h.iter().enumerate() {
        events.push((x0, 0, i));
        events.push((x1, 2, i));
    }
    for (i, &(x, _, _)) in v.iter().enumerate() {
        events.push((x, 1, i));
    }
    events.sort_unstable();
    let mut active: BTreeSet<usize> = BTreeSet::new();
    let mut found = vec![0; v.len()];
    for (_, kind, i) in events {
        match kind {
            0 => {
                active.insert(i);
            }
            2 => {
                active.remove(&i);
            }
            _ => {
                let (_, a, b) = v[i];
                found[i] = active
                    .iter()
                    .filter(|&&k| (a..=b).contains(&h[k].2))
                    .count();
            }
        }
    }
    found
}

pub fn suffix_hits(source: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut offsets: Vec<_> = (0..source.len()).collect();
    offsets.sort_unstable_by(|&i, &j| source[i..].cmp(&source[j..]));
    let key = |i| &source[i..source.len().min(i + pattern.len())];
    let lo = offsets.partition_point(|&i| key(i) < pattern);
    let hi = offsets.partition_point(|&i| key(i) <= pattern);
    offsets[lo..hi].to_vec()
}

pub fn transpose_trace(rows: usize, cols: usize, recursive: bool, block: usize) -> Vec<usize> {
    fn tiles(r: usize, c: usize, h: usize, w: usize, visit: &mut impl FnMut(usize, usize)) {
        if h == 1 && w == 1 {
            visit(r, c);
        } else if h >= w {
            let m = h / 2;
            tiles(r, c, m, w, visit);
            tiles(r + m, c, h - m, w, visit);
        } else {
            let m = w / 2;
            tiles(r, c, h, m, visit);
            tiles(r, c + m, h, w - m, visit);
        }
    }
    let mut trace = Vec::new();
    let dst = (rows * cols).div_ceil(block) * block;
    let mut visit = |r, c| {
        trace.push(r * cols + c);
        trace.push(dst + c * rows + r);
    };
    if rows > 0 && cols > 0 {
        if recursive {
            tiles(0, 0, rows, cols, &mut visit);
        } else {
            for r in 0..rows {
                for c in 0..cols {
                    visit(r, c);
                }
            }
        }
    }
    trace
}

pub fn tiled_matmul(a: &[Vec<i32>], b: &[Vec<i32>], tile: usize) -> Vec<Vec<i32>> {
    let n = a.len();
    let mut c = vec![vec![0; n]; n];
    for ii in (0..n).step_by(tile) {
        for jj in (0..n).step_by(tile) {
            for kk in (0..n).step_by(tile) {
                for i in ii..n.min(ii + tile) {
                    for k in kk..n.min(kk + tile) {
                        for j in jj..n.min(jj + tile) {
                            c[i][j] += a[i][k] * b[k][j];
                        }
                    }
                }
            }
        }
    }
    c
}

pub fn tree_search_counts(depth: u32) -> [usize; 3] {
    fn dfs(limit: u32) -> usize {
        if limit == 0 {
            1
        } else {
            1 + dfs(limit - 1) + dfs(limit - 1)
        }
    }
    [
        (0..=depth).map(|d| 1 << d).sum(),
        (0..=depth).map(dfs).sum(),
        depth as usize + 1,
    ]
}

pub fn stripe(i: usize, unit: usize, devices: usize) -> (usize, usize) {
    (
        (i / unit) % devices,
        (i / (unit * devices)) * unit + i % unit,
    )
}

pub fn extent_runs(
    extents: &[(usize, usize, usize)],
    low: usize,
    length: usize,
) -> Vec<(usize, usize)> {
    extents
        .iter()
        .filter_map(|&(logical, physical, size)| {
            let first = low.max(logical);
            let last = (low + length).min(logical + size);
            (first < last).then(|| (physical + first - logical, last - first))
        })
        .collect()
}

pub fn join_costs(outer: usize, inner: usize, memory: usize) -> [usize; 2] {
    assert!(memory >= 3);
    [
        outer + outer.div_ceil(memory - 2) * inner,
        3 * (outer + inner),
    ]
}

pub fn cross_socket_bytes(placements: &[usize], root: usize, width: usize) -> [usize; 2] {
    let distant: Vec<_> = placements.iter().filter(|&&g| g != root).collect();
    [
        distant.len() * width,
        distant.into_iter().collect::<BTreeSet<_>>().len() * width,
    ]
}

pub fn sample_partition(values: &[i32], splitters: &[i32]) -> (Vec<usize>, Vec<i32>) {
    let mut buckets = vec![Vec::new(); splitters.len() + 1];
    for &x in values {
        buckets[splitters.partition_point(|&s| s < x)].push(x);
    }
    let counts = buckets.iter().map(Vec::len).collect();
    for b in &mut buckets {
        b.sort_unstable();
    }
    (counts, buckets.into_iter().flatten().collect())
}
