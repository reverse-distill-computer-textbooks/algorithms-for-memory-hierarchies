"""Deterministic teaching models; counts are not wall-clock measurements."""

from bisect import bisect_left, bisect_right
from heapq import merge
import sys
from itertools import takewhile


def misses(trace, block, sets, ways):
    cache = [[] for _ in range(sets)]
    count = 0
    for address in trace:
        line = address // block
        group = cache[line % sets]
        if line in group:
            group.remove(line)
        else:
            count += 1
            if len(group) == ways:
                group.pop(0)
        group.append(line)
    return count


def leaf_range(leaves, low, high):
    """Dense static B+ tree leaves and implicit separators; no rebalancing."""
    if not leaves or low > high:
        return []
    start = bisect_right([leaf[0] for leaf in leaves[1:]], low)
    return list(takewhile(lambda x: x <= high, (x for leaf in leaves[start:] for x in leaf if x >= low)))


def external_sort(values, run_size, block, fan_in):
    assert fan_in >= 2 and run_size >= block and run_size % block == 0
    assert (fan_in + 1) * block <= run_size
    runs = [sorted(values[i:i + run_size]) for i in range(0, len(values), run_size)]
    blocks = lambda run: (len(run) + block - 1) // block
    transfers = 2 * sum(map(blocks, runs))
    while len(runs) > 1:
        merged = [list(merge(*runs[i:i + fan_in])) for i in range(0, len(runs), fan_in)]
        transfers += sum(map(blocks, runs)) + sum(map(blocks, merged))
        runs = merged
    return (runs[0] if runs else []), transfers


def bfs(size, edges, start):
    levels = [-1] * size
    levels[start] = 0
    frontier, depth = {start}, 0
    edges = sorted(edges)
    while frontier:
        following = {v for u, v in edges if u in frontier and levels[v] < 0}
        depth += 1
        for v in following:
            levels[v] = depth
        frontier = following
    return levels


def forest_weight(size, edges):
    parent = list(range(size))

    def root(x):
        while parent[x] != x:
            x = parent[x]
        return x

    total = 0
    while True:
        best = {}
        for w, u, v in edges:
            a, b = root(u), root(v)
            if a != b:
                for c in (a, b):
                    best[c] = min((w, u, v), best.get(c, (w, u, v)))
        if not best:
            return total
        for w, u, v in sorted(set(best.values())):
            a, b = root(u), root(v)
            if a != b:
                parent[b] = a
                total += w


def intersections(horizontals, verticals):
    events = [(x, kind, i) for i, (x0, x1, _) in enumerate(horizontals)
              for x, kind in ((x0, 0), (x1, 2))]
    events.extend((x, 1, i) for i, (x, _, _) in enumerate(verticals))
    active, found = set(), [0] * len(verticals)
    for _, kind, i in sorted(events):
        if kind == 0:
            active.add(i)
        elif kind == 2:
            active.remove(i)
        else:
            _, low, high = verticals[i]
            found[i] = sum(low <= horizontals[k][2] <= high for k in active)
    return found


def suffix_hits(source, pattern):
    """ASCII toy suffix array: build and materialize prefix keys for clarity."""
    offsets = sorted(range(len(source)), key=lambda i: source[i:])
    keys = [source[i:i + len(pattern)] for i in offsets]
    return offsets[bisect_left(keys, pattern):bisect_right(keys, pattern)]


def transpose_order(rows, cols, recursive=False):
    def tiles(r, c, height, width):
        if height == width == 1:
            yield r, c
        elif height >= width:
            middle = height // 2
            yield from tiles(r, c, middle, width)
            yield from tiles(r + middle, c, height - middle, width)
        else:
            middle = width // 2
            yield from tiles(r, c, height, middle)
            yield from tiles(r, c + middle, height, width - middle)

    if rows and cols:
        if recursive:
            yield from tiles(0, 0, rows, cols)
        else:
            yield from ((r, c) for r in range(rows) for c in range(cols))


def transpose_trace(rows, cols, recursive, block):
    # Keep source and destination disjoint even for an unaligned matrix size.
    dst = ((rows * cols + block - 1) // block) * block
    for r, c in transpose_order(rows, cols, recursive):
        yield r * cols + c
        yield dst + c * rows + r


def tiled_matmul(a, b, tile):
    n = len(a)
    c = [[0] * n for _ in range(n)]
    for ii in range(0, n, tile):
        for jj in range(0, n, tile):
            for kk in range(0, n, tile):
                for i in range(ii, min(ii + tile, n)):
                    for k in range(kk, min(kk + tile, n)):
                        for j in range(jj, min(jj + tile, n)):
                            c[i][j] += a[i][k] * b[k][j]
    return c


def tree_search_counts(depth):
    """Visit a full binary tree with the goal at the final leaf."""
    def dfs(limit):
        return 1 if limit == 0 else 1 + dfs(limit - 1) + dfs(limit - 1)

    bfs_visits = sum(2 ** level for level in range(depth + 1))
    return bfs_visits, sum(dfs(limit) for limit in range(depth + 1)), depth + 1


def stripe(i, unit, devices):
    return (i // unit) % devices, (i // (unit * devices)) * unit + i % unit


def extent_runs(extents, low, length):
    """Read allocated runs only; sparse-file holes do not return a run."""
    result = []
    for logical, physical, size in extents:
        first, last = max(logical, low), min(logical + size, low + length)
        if first < last:
            result.append((physical + first - logical, last - first))
    return result


def join_costs(outer, inner, memory):
    usable = memory - 2
    assert usable > 0
    loops = outer + ((outer + usable - 1) // usable) * inner
    return loops, 3 * (outer + inner)


def cross_socket_bytes(placements, root_group, width):
    distant = [group for group in placements if group != root_group]
    return len(distant) * width, len(set(distant)) * width


def sample_partition(values, splitters):
    buckets = [[] for _ in range(len(splitters) + 1)]
    for x in values:
        buckets[bisect_left(splitters, x)].append(x)
    return [len(b) for b in buckets], [x for b in buckets for x in sorted(b)]


def demo(n):
    if n == 1:
        return misses(range(64), 4, 1, 4), misses((8*r+c for c in range(8) for r in range(8)), 4, 1, 4)
    if n == 2:
        return leaf_range([[2, 5, 7, 9], [10, 13, 17, 20], [22, 28, 32, 35]], 9, 22)
    if n == 3:
        v = list(range(95, -1, -1))
        out, transfers = external_sort(v, 16, 4, 3)
        assert out == sorted(v)
        return [transfers]
    if n == 4:
        return bfs(5, [(0, 1), (0, 2), (1, 3), (2, 3), (3, 0), (3, 4)], 0)
    if n == 5:
        return [forest_weight(4, [(2, 0, 1), (6, 0, 2), (5, 1, 2), (8, 1, 3), (1, 2, 3)])]
    if n == 6:
        return intersections([(0, 4, 2), (2, 5, 7)], [(4, 2, 6), (5, 0, 9)])
    if n == 7:
        return suffix_hits("mississippi", "iss")
    if n == 8:
        return misses([0, 16] * 3, 4, 4, 1), misses([0, 16] * 3, 4, 1, 4)
    if n == 9:
        return [misses(transpose_trace(8, 8, recursive, 4), 4, 1, 8) for recursive in (False, True)]
    if n == 10:
        return [x for row in tiled_matmul([[1, 2], [3, 4]], [[5, 6], [7, 8]], 1) for x in row]
    if n == 11:
        return tree_search_counts(3)
    if n == 12:
        assignment = [stripe(i, 2, 3)[0] for i in range(12)]
        return [assignment.count(d) for d in range(3)]
    if n == 13:
        return [f"{p}:{size}" for p, size in extent_runs([(0, 80, 4), (4, 200, 4)], 2, 4)]
    if n == 14:
        return join_costs(12, 20, 5)
    if n == 15:
        return cross_socket_bytes([0] * 4 + [1] * 4, 0, 8)
    if n == 16:
        counts, out = sample_partition([9, 1, 7, 1, 6, 2, 8, 1], [2, 7])
        return [*counts, ":", *out]
    raise ValueError("chapter must be between 1 and 16")


if __name__ == "__main__":
    for chapter in (map(int, sys.argv[1:]) if len(sys.argv) > 1 else range(1, 17)):
        print(f"{chapter:02}", *demo(chapter))
