// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

struct Solution {}

impl Solution {
    pub fn find_distance(root: Option<Rc<RefCell<TreeNode>>>, p: i32, q: i32) -> i32 {
        const LOG: usize = 16;
        let mut parents = vec![0; 10001];
        let mut layers = vec![0; 10001];
        let mut queue = Vec::new();
        let mut index_of: HashMap<i32, usize> = HashMap::new();

        queue.push((root, 0, 1));
        while let Some((curr, parent_index, layer)) = queue.pop() {
            if curr.is_none() {
                continue;
            }
            let curr = curr.unwrap();

            let (left, right, val) = {
                let n = curr.as_ref().borrow();
                (n.left.clone(), n.right.clone(), n.val)
            };
            let index = index_of.len();
            index_of.insert(val, index);
            layers[index] = layer;
            parents[index] = parent_index;
            queue.push((left, index, layer + 1));
            queue.push((right, index, layer + 1));
        }
        let (p, q) = (index_of[&p], index_of[&q]);

        let mut ancestors = vec![vec![0; 10001]; LOG];
        ancestors[0] = parents;
        for i in 1..LOG {
            for j in 0..10001 {
                let half_way = ancestors[i - 1][j];
                ancestors[i][j] = ancestors[i - 1][half_way];
            }
        }

        Self::jump(&layers, &ancestors, p, q)
    }

    fn jump(layer: &[usize], ancestors: &[Vec<usize>], mut p: usize, mut q: usize) -> i32 {
        if layer[p] < layer[q] {
            std::mem::swap(&mut p, &mut q);
        }

        let mut diff = (layer[p] - layer[q]) as i32;
        let mut count = diff;
        while diff > 0 {
            let step = diff & (!diff + 1);
            let idx = (step.ilog2()) as usize;
            p = ancestors[idx][p];
            diff = diff - step;
        }

        while p != q {
            p = ancestors[0][p];
            q = ancestors[0][q];
            count += 2;
        }

        count
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::collections::VecDeque;

    // 用 LeetCode 的層序陣列建樹，None 代表空位
    fn build_tree(values: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
        let root = Rc::new(RefCell::new(TreeNode::new(values.first().copied()??)));
        let mut waiting_nodes = VecDeque::from([root.clone()]);
        let mut index = 1;
        while let Some(node) = waiting_nodes.pop_front() {
            if let Some(Some(value)) = values.get(index) {
                let child = Rc::new(RefCell::new(TreeNode::new(*value)));
                node.borrow_mut().left = Some(child.clone());
                waiting_nodes.push_back(child);
            }
            if let Some(Some(value)) = values.get(index + 1) {
                let child = Rc::new(RefCell::new(TreeNode::new(*value)));
                node.borrow_mut().right = Some(child.clone());
                waiting_nodes.push_back(child);
            }
            index += 2;
        }
        Some(root)
    }

    //            3
    //          /   \
    //         5     1
    //        / \   / \
    //       6   2 0   8
    //          / \
    //         7   4
    fn example_tree() -> Option<Rc<RefCell<TreeNode>>> {
        build_tree(&[
            Some(3),
            Some(5),
            Some(1),
            Some(6),
            Some(2),
            Some(0),
            Some(8),
            None,
            None,
            Some(7),
            Some(4),
        ])
    }

    #[test]
    fn case1() {
        // 5 → 3 → 1 → 0
        assert_eq!(Solution::find_distance(example_tree(), 5, 0), 3);
    }

    #[test]
    fn case2() {
        // 5 → 2 → 7
        assert_eq!(Solution::find_distance(example_tree(), 5, 7), 2);
    }

    #[test]
    fn case3() {
        assert_eq!(Solution::find_distance(example_tree(), 5, 5), 0);
    }

    #[test]
    fn case4_bigger_value_is_shallower() {
        // 8 在第 3 層、7 在第 4 層：值大的反而比較淺
        // 7 → 2 → 5 → 3 → 1 → 8
        assert_eq!(Solution::find_distance(example_tree(), 7, 8), 5);
    }

    #[test]
    fn case5_smaller_value_is_shallower() {
        // 0 在第 3 層、7 在第 4 層
        // 0 → 1 → 3 → 5 → 2 → 7
        assert_eq!(Solution::find_distance(example_tree(), 0, 7), 5);
    }

    #[test]
    fn case7_big_values() {
        // 1000000000 為根，7 和 500000000 是它的左右子
        let root = build_tree(&[Some(1_000_000_000), Some(7), Some(500_000_000)]);
        assert_eq!(Solution::find_distance(root, 7, 500_000_000), 2);
    }

    #[test]
    fn case6_single_node() {
        assert_eq!(Solution::find_distance(build_tree(&[Some(0)]), 0, 0), 0);
    }
}
