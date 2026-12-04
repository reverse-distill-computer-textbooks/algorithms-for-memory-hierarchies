from itertools import combinations
import unittest

from labs.hierarchy import (
    bfs, cross_socket_bytes, extent_runs, external_sort, forest_weight, intersections,
    join_costs, leaf_range, misses, sample_partition, stripe, suffix_hits, tiled_matmul,
    transpose_order, transpose_trace, tree_search_counts,
)


def kruskal_oracle(size, edges):
    groups = [{i} for i in range(size)]
    score = 0
    for weight, u, v in sorted(edges):
        a, b = (next(i for i, group in enumerate(groups) if x in group) for x in (u,v))
        if a != b:
            groups[a] |= groups[b]
            groups.pop(b)
            score += weight
    return score


class HierarchyTests(unittest.TestCase):
    def test_conflict_capacity_and_empty(self):
        self.assertEqual(misses([], 4, 4, 2), 0)
        self.assertEqual(misses([0,16] * 3, 4, 4, 1), 6)
        self.assertEqual(misses([0,16] * 3, 4, 2, 2), 2)
        self.assertEqual(misses(range(8), 4, 1, 1), 2)

    def test_leaf_boundaries(self):
        leaves = [[0, 10], [20, 30], [40]]
        self.assertEqual(leaf_range(leaves, 20, 30), [20, 30])
        self.assertEqual(leaf_range(leaves, 11, 19), [])
        self.assertEqual(leaf_range(leaves, -2, 2), [0])
        self.assertEqual(leaf_range(leaves, 3, 2), [])

    def test_merge_partial_run(self):
        values = list(reversed([2, 2, 3, 4, 7, 7, 9, 10, 11]))
        self.assertEqual(external_sort(values, 6, 2, 2), (sorted(values), 20))
        self.assertEqual(external_sort([], 6, 2, 2), ([], 0))

    def test_bfs_edges(self):
        self.assertEqual(bfs(5, [(0,1),(0,2),(1,3),(2,3),(3,0),(3,3)], 0), [0,1,1,2,-1])
        self.assertEqual(bfs(1, [], 0), [0])

    def test_forest_all_simple_four_vertex_graphs(self):
        pairs = list(combinations(range(4), 2))
        for mask in range(1 << len(pairs)):
            edges = [(i % 3 - 1, u, v) for i,(u,v) in enumerate(pairs) if mask & (1 << i)]
            self.assertEqual(forest_weight(4, edges), kruskal_oracle(4, edges), edges)

    def test_sweep_inclusive_and_duplicate_y(self):
        h = [(0,1,2), (1,3,2), (1,1,2), (2,4,3)]
        v = [(1,2,2), (2,2,3), (5,0,4)]
        oracle = [sum(x0 <= x <= x1 and a <= y <= b for x0,x1,y in h) for x,a,b in v]
        self.assertEqual(intersections(h, v), oracle)

    def test_suffix_matches_brute_force(self):
        text = "mississippi"
        for pattern in ("i", "iss", "ss", "s", "m", "x", "pp", "mississippi", "mississippii"):
            self.assertEqual(sorted(suffix_hits(text, pattern)),
                             [i for i in range(len(text)) if text.startswith(pattern, i)])

    def test_rectangular_recursive_transpose(self):
        for rows, cols in [(1,5),(5,1),(3,7),(8,8),(0,2)]:
            self.assertEqual(sorted(transpose_order(rows, cols, True)),
                             list(transpose_order(rows, cols)))
        self.assertEqual(misses(transpose_trace(8,8,False,4),4,1,8), 80)
        self.assertEqual(misses(transpose_trace(8,8,True,4),4,1,8), 32)

    def test_tiled_product_partial_tile(self):
        a = [[1,2,3],[2,1,0],[0,1,2]]
        b = [[3,2,1],[1,2,3],[3,1,2]]
        oracle = [[sum(x*y for x,y in zip(row, col)) for col in zip(*b)] for row in a]
        for tile in range(1, 5):
            self.assertEqual(tiled_matmul(a,b,tile), oracle)

    def test_storage_model(self):
        self.assertEqual([stripe(i,2,3) for i in range(0,19,6)], [(0,0),(0,2),(0,4),(0,6)])
        self.assertEqual(extent_runs([(0,8,2),(5,19,3)],1,5), [(9,1),(19,1)])
        self.assertEqual(extent_runs([(0,8,2)],4,1), [])
        self.assertEqual(join_costs(12,20,4), (132,96))

    def test_topology_and_skew(self):
        self.assertEqual(tree_search_counts(0), (1,1,1))
        self.assertEqual(cross_socket_bytes([0,0,1,2,2],0,8), (24,16))
        self.assertEqual(sample_partition([1]*8,[2,7]), ([8,0,0],[1]*8))
        self.assertEqual(sample_partition([],[]), ([0],[]))
