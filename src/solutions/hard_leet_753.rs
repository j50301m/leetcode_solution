struct Solution {}

impl Solution {
    pub fn crack_safe(n: i32, k: i32) -> String {
        let (n, k) = (n as usize, k as usize);
        let node_len = k.pow(n as u32 - 1) as usize;
        let nodes = (0..node_len).collect::<Vec<usize>>();
        let mut graph = vec![Vec::new(); node_len]; // (next,digit)
        for (idx, &node) in nodes.iter().enumerate() {
            let edges = Self::get_edges(node, k, node_len);
            graph[idx] = edges;
        }

        let mut stack = vec![(0, 0)];
        let mut reverse_paths = Vec::new();
        while let Some(&(curr_node, curr_digit)) = stack.last() {
            if let Some((next, digit)) = graph.get_mut(curr_node).and_then(Vec::pop) {
                stack.push((next, digit));
            } else {
                stack.pop();
                reverse_paths.push(curr_digit);
            }
        }

        reverse_paths.pop();
        reverse_paths.resize(reverse_paths.len() + n - 1, 0);
        reverse_paths.reverse();
        reverse_paths
            .iter()
            .map(|&x| x.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    fn get_edges(curr_node: usize, k: usize, node_len: usize) -> Vec<(usize, usize)> {
        (0..k)
            .map(|digit| {
                let next = (curr_node * k + digit) % node_len;
                (next, digit)
            })
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn returns_a_shortest_string_covering_every_password() {
        for n in 1usize..=4 {
            for k in 1usize..=10 {
                let password_count = k.pow(n as u32);
                if password_count > 4096 {
                    continue;
                }

                let answer = Solution::crack_safe(n as i32, k as i32);
                let digits = answer.as_bytes();
                let allowed_digits = b'0'..b'0' + k as u8;
                assert_eq!(digits.len(), password_count + n - 1, "n={n}, k={k}");
                assert!(
                    digits.iter().all(|digit| allowed_digits.contains(digit)),
                    "n={n}, k={k}: invalid digit in {answer:?}"
                );

                let windows: HashSet<_> = digits.windows(n).collect();
                assert_eq!(windows.len(), password_count, "n={n}, k={k}");
            }
        }
    }
}
