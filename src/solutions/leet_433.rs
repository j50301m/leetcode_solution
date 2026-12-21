use std::collections::{HashMap, VecDeque};

struct Solution {}

impl Solution {
    pub fn min_mutation(start_gene: String, end_gene: String, bank: Vec<String>) -> i32 {
        let (start, end) = (start_gene.as_bytes(), end_gene.as_bytes());
        let (conversion, n) = Self::build_alias(&start_gene, &end_gene, &bank);
        let mut graph = vec![Vec::new(); n];

        let &start_node = conversion.get(&start_gene).unwrap();
        let &end_node = conversion.get(&end_gene).unwrap();
        for s in bank.iter() {
            let b = s.as_bytes();
            let &node = conversion.get(s).unwrap();
            if Self::is_adjacent(start, b) {
                graph[start_node].push(node);
            }
            if Self::is_adjacent(end, b) {
                graph[end_node].push(node);
            }
        }
        for i in 0..bank.len() {
            let node_i = conversion[&bank[i]];
            for j in i + 1..bank.len() {
                let node_j = conversion[&bank[j]];
                if Self::is_adjacent(bank[i].as_bytes(), bank[j].as_bytes()) {
                    graph[node_i].push(node_j);
                    graph[node_j].push(node_i);
                }
            }
        }

        let mut queue = VecDeque::new();
        let mut visited = vec![i32::MAX; n];
        queue.push_front(start_node);
        visited[start_node] = 0;
        while let Some(node) = queue.pop_back() {
            let cost = visited[node];
            if node == end_node {
                return cost;
            }

            for &next in graph[node].iter() {
                if cost + 1 >= visited[next] {
                    continue;
                }

                visited[next] = cost + 1;
                queue.push_front(next);
            }
        }

        -1
    }
    fn build_alias(
        start: &String,
        end: &String,
        bank: &[String],
    ) -> (HashMap<String, usize>, usize) {
        let mut map = HashMap::new();
        map.insert(start.to_string(), 0);
        let mut idx = 1;
        for s in bank.iter() {
            map.insert(s.to_string(), idx);
            idx += 1;
        }
        map.insert(end.to_string(), idx);
        (map, idx + 1)
    }

    fn is_adjacent(a: &[u8], b: &[u8]) -> bool {
        let mut miss_count = 0;
        for (x, y) in a.iter().zip(b) {
            if x != y {
                miss_count += 1;
            }
            if miss_count > 1 {
                return false;
            }
        }
        miss_count == 1
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let start_gene: String = "AACCGGTT".to_string();
        let end_gene: String = "AACCGGTA".to_string();
        let bank: Vec<String> = vec!["AACCGGTA".to_string()];
        assert_eq!(Solution::min_mutation(start_gene, end_gene, bank), 1);
    }

    #[test]
    fn case2() {
        let start_gene: String = "AACCGGTT".to_string();
        let end_gene: String = "AAACGGTA".to_string();
        let bank: Vec<String> = vec![
            "AACCGGTA".to_string(),
            "AACCGCTA".to_string(),
            "AAACGGTA".to_string(),
        ];
        assert_eq!(Solution::min_mutation(start_gene, end_gene, bank), 2);
    }
}
