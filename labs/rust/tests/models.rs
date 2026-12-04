use hierarchy_labs::*;

#[test]
fn compare_cache_organizations() {
    assert_eq!(misses([0, 16, 0, 16, 0, 16], 4, 4, 1), 6);
    assert_eq!(misses([0, 16, 0, 16, 0, 16], 4, 2, 2), 2);
}

#[test]
fn run_boundaries_and_sorted_output() {
    let input = [11, 10, 9, 7, 7, 4, 3, 2, 2];
    assert_eq!(
        external_sort(&input, 6, 2, 2),
        (vec![2, 2, 3, 4, 7, 7, 9, 10, 11], 20)
    );
    assert_eq!(
        leaf_range(&[&[0, 10], &[20, 30]], 11, 19),
        Vec::<i32>::new()
    );
}

#[test]
fn sparse_disconnected_and_tied_edges() {
    assert_eq!(bfs(4, &[(0, 1), (1, 0), (1, 2), (0, 2)], 0), [0, 1, 1, -1]);
    assert_eq!(
        forest_weight(6, &[(1, 0, 1), (1, 0, 2), (1, 1, 2), (2, 3, 4), (99, 4, 4)]),
        4
    );
}

#[test]
fn closed_intersections_and_prefix_range() {
    assert_eq!(
        intersections(&[(0, 1, 2), (1, 3, 2), (1, 1, 2)], &[(1, 2, 2), (3, 3, 3)]),
        [3, 0]
    );
    assert_eq!(suffix_hits(b"mississippi", b"ss"), [5, 2]);
    assert!(suffix_hits(b"mississippi", b"x").is_empty());
}

#[test]
fn transpose_matches_coordinate_oracle() {
    for (r, c) in [(1_usize, 5), (5, 1), (3, 7), (8, 8), (0, 3)] {
        let expected: Vec<_> = (0..r)
            .flat_map(|i| (0..c).map(move |j| (i * c + j, (r * c).div_ceil(4) * 4 + j * r + i)))
            .collect();
        let trace = transpose_trace(r, c, true, 4);
        let mut pairs: Vec<_> = trace.chunks_exact(2).map(|x| (x[0], x[1])).collect();
        pairs.sort_unstable();
        assert_eq!(pairs, expected);
    }
    let a = [vec![1, 2, 3], vec![0, 1, 0], vec![0, 0, 1]];
    assert_eq!(
        tiled_matmul(&a, &a, 2),
        [vec![1, 4, 6], vec![0, 1, 0], vec![0, 0, 1]]
    );
}

#[test]
fn routing_and_planning_cases() {
    assert_eq!(stripe(18, 2, 3), (0, 6));
    assert_eq!(extent_runs(&[(5, 19, 3), (9, 99, 1)], 6, 2), [(20, 2)]);
    assert_eq!(extent_runs(&[(0, 8, 2)], 4, 1), []);
    assert_eq!(join_costs(12, 20, 4), [132, 96]);
    assert_eq!(cross_socket_bytes(&[0, 0, 1, 2, 2], 0, 8), [24, 16]);
    assert_eq!(tree_search_counts(1), [3, 4, 2]);
}

#[test]
fn duplicates_expose_skew() {
    assert_eq!(
        sample_partition(&[1; 8], &[2, 7]),
        (vec![8, 0, 0], vec![1; 8])
    );
    assert_eq!(
        sample_partition(&[3, 0, 5, 6, 1], &[2, 5]),
        (vec![2, 2, 1], vec![0, 1, 3, 5, 6])
    );
}
