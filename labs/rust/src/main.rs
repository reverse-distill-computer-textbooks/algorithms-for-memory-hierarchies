use hierarchy_labs::*;

fn joined(values: impl IntoIterator<Item = impl ToString>) -> String {
    values
        .into_iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn demo(n: usize) -> String {
    match n {
        1 => joined([
            misses(0..64, 4, 1, 4),
            misses((0..8).flat_map(|c| (0..8).map(move |r| 8 * r + c)), 4, 1, 4),
        ]),
        2 => joined(leaf_range(
            &[&[2, 5, 7, 9], &[10, 13, 17, 20], &[22, 28, 32, 35]],
            9,
            22,
        )),
        3 => {
            let (out, transfers) = external_sort(&(0..96).rev().collect::<Vec<_>>(), 16, 4, 3);
            assert!(out.into_iter().eq(0..96));
            transfers.to_string()
        }
        4 => joined(bfs(5, &[(0, 1), (0, 2), (1, 3), (2, 3), (3, 0), (3, 4)], 0)),
        5 => forest_weight(4, &[(2, 0, 1), (6, 0, 2), (5, 1, 2), (8, 1, 3), (1, 2, 3)]).to_string(),
        6 => joined(intersections(
            &[(0, 4, 2), (2, 5, 7)],
            &[(4, 2, 6), (5, 0, 9)],
        )),
        7 => joined(suffix_hits(b"mississippi", b"iss")),
        8 => joined([
            misses([0, 16, 0, 16, 0, 16], 4, 4, 1),
            misses([0, 16, 0, 16, 0, 16], 4, 1, 4),
        ]),
        9 => joined([false, true].map(|recur| misses(transpose_trace(8, 8, recur, 4), 4, 1, 8))),
        10 => joined(
            tiled_matmul(&[vec![1, 2], vec![3, 4]], &[vec![5, 6], vec![7, 8]], 1)
                .into_iter()
                .flatten(),
        ),
        11 => joined(tree_search_counts(3)),
        12 => {
            let mut loads = [0; 3];
            for i in 0..12 {
                loads[stripe(i, 2, 3).0] += 1;
            }
            joined(loads)
        }
        13 => joined(
            extent_runs(&[(0, 80, 4), (4, 200, 4)], 2, 4)
                .into_iter()
                .map(|(p, n)| format!("{p}:{n}")),
        ),
        14 => joined(join_costs(12, 20, 5)),
        15 => joined(cross_socket_bytes(&[0, 0, 0, 0, 1, 1, 1, 1], 0, 8)),
        16 => {
            let (count, sorted) = sample_partition(&[9, 1, 7, 1, 6, 2, 8, 1], &[2, 7]);
            format!("{} : {}", joined(count), joined(sorted))
        }
        _ => panic!("chapter must be between 1 and 16"),
    }
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let chapters: Vec<usize> = if args.peek().is_none() {
        (1..=16).collect()
    } else {
        args.map(|x| x.parse().expect("chapter number")).collect()
    };
    for n in chapters {
        println!("{n:02} {}", demo(n));
    }
}
