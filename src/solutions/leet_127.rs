use std::collections::{HashMap, VecDeque};

struct Solution {}

impl Solution {
    pub fn ladder_length(begin_word: String, end_word: String, word_list: Vec<String>) -> i32 {
        let (idx_list, graph) = Self::build_map(&begin_word, &word_list);

        let mut visited = vec![i32::MAX; word_list.len() + 1];
        let mut queue = VecDeque::from([(0usize, 1)]);
        let Some(&end) = idx_list.get(end_word.as_bytes()) else {
            return 0;
        };
        while let Some((node, cost)) = queue.pop_back() {
            if end == node {
                return cost;
            }

            let cost = cost + 1;
            for &next in graph[node].iter() {
                if visited[next] <= cost {
                    continue;
                }

                visited[next] = cost;
                queue.push_front((next, cost));
            }
        }

        0
    }

    fn build_map<'a>(
        begin_word: &'a String,
        word_list: &'a [String],
    ) -> (HashMap<&'a [u8], usize>, Vec<Vec<usize>>) {
        let mut idx_list = HashMap::new();
        idx_list.insert(begin_word.as_bytes(), 0);
        let mut idx = 1usize;
        for s in word_list.iter() {
            idx_list.insert(s.as_bytes(), idx);
            idx += 1;
        }

        let mut graph = vec![Vec::new(); word_list.len() + 1];
        let begin = begin_word.as_bytes();
        for i in 0..word_list.len() {
            let b = word_list[i].as_bytes();
            if Self::is_adjacent(begin, b) {
                graph[0].push(idx_list[b]);
            }
        }

        for i in 0..word_list.len() - 1 {
            let a = word_list[i].as_bytes();
            for j in i + 1..word_list.len() {
                let b = word_list[j].as_bytes();
                if Self::is_adjacent(a, b) {
                    graph[idx_list[a]].push(idx_list[b]);
                    graph[idx_list[b]].push(idx_list[a]);
                }
            }
        }

        (idx_list, graph)
    }

    fn is_adjacent(a: &[u8], b: &[u8]) -> bool {
        let mut count = 1;
        for (&c1, &c2) in a.iter().zip(b) {
            if c1 != c2 {
                count -= 1;
            }
            if count < 0 {
                return false;
            }
        }

        count == 0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let begin_word: String = "hit".to_string();
        let end_word: String = "cog".to_string();
        let word_list: Vec<String> = vec![
            "hot".to_string(),
            "dot".to_string(),
            "dog".to_string(),
            "lot".to_string(),
            "log".to_string(),
            "cog".to_string(),
        ];
        assert_eq!(Solution::ladder_length(begin_word, end_word, word_list), 5);
    }

    #[test]
    fn case2() {
        let begin_word: String = "hit".to_string();
        let end_word: String = "cog".to_string();
        let word_list: Vec<String> = vec![
            "hot".to_string(),
            "dot".to_string(),
            "dog".to_string(),
            "lot".to_string(),
            "log".to_string(),
        ];
        assert_eq!(Solution::ladder_length(begin_word, end_word, word_list), 0);
    }
}
