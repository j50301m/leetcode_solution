struct Solution {}

impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        let (m, n) = (m as usize, n as usize);
        let mut group = group
            .into_iter()
            .map(|x| if x == -1 { usize::MAX } else { x as usize })
            .collect::<Vec<usize>>();
        let mut group_len = m;
        for group in group.iter_mut() {
            if *group == usize::MAX {
                *group = group_len;
                group_len += 1;
            }
        }

        let mut group_graph = vec![0usize; group_len];
        let mut group_next = vec![Vec::new(); group_len];
        let mut item_graph = vec![0usize; n];
        let mut item_next = vec![Vec::new(); n];
        for (curr, items) in before_items.iter().enumerate() {
            let curr_group = group[curr];
            for &before in items {
                let pre_group = group[before as usize];
                if pre_group != curr_group {
                    group_next[pre_group].push(curr_group);
                    group_graph[curr_group] += 1;
                } else {
                    item_next[before as usize].push(curr);
                    item_graph[curr] += 1;
                }
            }
        }

        let Some(group_order) = Self::sort(group_graph, group_next) else {
            return vec![];
        };
        let Some(item_order) = Self::sort(item_graph, item_next) else {
            return vec![];
        };
        let mut items = vec![Vec::new(); group_len];
        for item in item_order {
            items[group[item]].push(item as i32);
        }

        group_order
            .iter()
            .flat_map(|&group_idx| items[group_idx].iter().copied())
            .collect()
    }

    fn sort(mut graph: Vec<usize>, next: Vec<Vec<usize>>) -> Option<Vec<usize>> {
        let mut stack = graph
            .iter()
            .enumerate()
            .filter_map(|(node, x)| if *x == 0 { Some(node) } else { None })
            .collect::<Vec<usize>>();

        let mut result = Vec::new();
        while let Some(node) = stack.pop() {
            for &n in next[node].iter() {
                graph[n] -= 1;
                if graph[n] == 0 {
                    stack.push(n);
                }
            }
            result.push(node);
        }
        if result.len() != graph.len() {
            return None;
        }
        Some(result)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::collections::HashSet;

    // 題目答案不唯一，所以不比對固定陣列，改成檢查三件事：
    // 1. 是 0..n 的排列  2. 每條 before_items 箭頭都成立  3. 同組相鄰
    fn assert_valid(n: i32, group: &[i32], before_items: &[Vec<i32>], answer: &[i32]) {
        let n = n as usize;
        assert_eq!(answer.len(), n, "答案長度不對: {answer:?}");

        let mut position = vec![usize::MAX; n];
        for (index, &item) in answer.iter().enumerate() {
            assert_eq!(
                position[item as usize],
                usize::MAX,
                "物品 {item} 出現兩次: {answer:?}"
            );
            position[item as usize] = index;
        }

        for (item, prev_items) in before_items.iter().enumerate() {
            for &prev_item in prev_items {
                assert!(
                    position[prev_item as usize] < position[item],
                    "{prev_item} 應該排在 {item} 前面: {answer:?}"
                );
            }
        }

        // 一個組一旦「離開」就不能再出現
        let mut finished_groups = HashSet::new();
        let mut previous_group = -1;
        for &item in answer {
            let current_group = group[item as usize];
            if current_group != previous_group {
                if previous_group != -1 {
                    finished_groups.insert(previous_group);
                }
                assert!(
                    !finished_groups.contains(&current_group),
                    "組 {current_group} 沒有連在一起: {answer:?}"
                );
            }
            previous_group = current_group;
        }
    }

    // LeetCode 範例 1
    #[test]
    fn case1() {
        let group = vec![-1, -1, 1, 0, 0, 1, 0, -1];
        let before_items = vec![
            vec![],
            vec![6],
            vec![5],
            vec![6],
            vec![3, 6],
            vec![],
            vec![],
            vec![],
        ];
        let answer = Solution::sort_items(8, 2, group.clone(), before_items.clone());
        assert_valid(8, &group, &before_items, &answer);
    }

    // LeetCode 範例 2：組 0 和組 1 之間有環
    #[test]
    fn case2() {
        let group = vec![-1, -1, 1, 0, 0, 1, 0, -1];
        let before_items = vec![
            vec![],
            vec![6],
            vec![5],
            vec![6],
            vec![3],
            vec![],
            vec![4],
            vec![],
        ];
        assert_eq!(
            Solution::sort_items(8, 2, group, before_items),
            Vec::<i32>::new()
        );
    }

    // 教學頁的例子
    #[test]
    fn tutorial_example() {
        let group = vec![0, 1, 0, -1, 1, -1];
        let before_items = vec![vec![3, 2], vec![2], vec![], vec![], vec![1, 5], vec![]];
        let answer = Solution::sort_items(6, 2, group.clone(), before_items.clone());
        assert_valid(6, &group, &before_items, &answer);
    }

    // 教學頁的有環例子：多加 1→3，組2 → 組0 → 組1 → 組2
    #[test]
    fn tutorial_group_cycle() {
        let group = vec![0, 1, 0, -1, 1, -1];
        let before_items = vec![vec![3, 2], vec![2], vec![], vec![1], vec![1, 5], vec![]];
        assert_eq!(
            Solution::sort_items(6, 2, group, before_items),
            Vec::<i32>::new()
        );
    }

    // 組內的環：同組的 0 和 1 互相要求在對方前面
    #[test]
    fn item_cycle_inside_group() {
        let group = vec![0, 0];
        let before_items = vec![vec![1], vec![0]];
        assert_eq!(
            Solution::sort_items(2, 1, group, before_items),
            Vec::<i32>::new()
        );
    }

    // 沒有任何規則：每個 -1 都要變成自己的組
    #[test]
    fn no_rules_all_ungrouped() {
        let group = vec![-1, -1, -1];
        let before_items = vec![vec![], vec![], vec![]];
        let answer = Solution::sort_items(3, 1, group.clone(), before_items.clone());
        assert_valid(3, &group, &before_items, &answer);
    }
}
