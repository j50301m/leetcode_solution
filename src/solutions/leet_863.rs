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

struct Solution {}

use std::cell::RefCell;
use std::rc::Rc;
impl Solution {
    pub fn distance_k(
        root: Option<Rc<RefCell<TreeNode>>>,
        target: Option<Rc<RefCell<TreeNode>>>,
        k: i32,
    ) -> Vec<i32> {
        let mut graph = vec![Vec::new(); 501];
        let target_val = target.unwrap().borrow().val as usize;
        Self::build_grpah(root, &mut graph);
        let mut stack = vec![(usize::MAX, target_val, 0)];
        let mut ans = Vec::new();
        while let Some((from, node, length)) = stack.pop() {
            if length == k {
                ans.push(node as i32);
                continue;
            }

            for &next in graph[node].iter() {
                if next == from {
                    continue;
                }

                stack.push((node, next, length + 1));
            }
        }

        ans
    }

    fn build_grpah(node: Option<Rc<RefCell<TreeNode>>>, graph: &mut Vec<Vec<usize>>) {
        let Some(node) = node else {
            return;
        };

        let (val, left, right) = {
            let n = node.borrow();
            (n.val as usize, n.left.clone(), n.right.clone())
        };

        if let Some(l) = left {
            let l_val = l.borrow().val as usize;
            graph[val].push(l_val);
            graph[l_val].push(val);
            Self::build_grpah(Some(l), graph);
        }

        if let Some(r) = right {
            let r_val = r.borrow().val as usize;
            graph[val].push(r_val);
            graph[r_val].push(val);
            Self::build_grpah(Some(r), graph);
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    type Link = Option<Rc<RefCell<TreeNode>>>;

    fn node(val: i32, left: Link, right: Link) -> Link {
        Some(Rc::new(RefCell::new(TreeNode { val, left, right })))
    }

    fn leaf(val: i32) -> Link {
        node(val, None, None)
    }

    //          3
    //        /   \
    //       5     1
    //      / \   / \
    //     6   2 0   8
    //        / \
    //       7   4
    // 回傳根節點，以及樹中的節點 5 和 7。
    fn example_tree() -> (Link, Link, Link) {
        let n7 = leaf(7);
        let n2 = node(2, n7.clone(), leaf(4));
        let n5 = node(5, leaf(6), n2);
        let root = node(3, n5.clone(), node(1, leaf(0), leaf(8)));
        (root, n5, n7)
    }

    #[track_caller]
    fn assert_distance_k(root: Link, target: Link, k: i32, expected: &[i32]) {
        let mut actual = Solution::distance_k(root, target, k);
        // 題目允許任意順序，排序後仍能檢查是否有重複節點。
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }

    #[test]
    fn case1() {
        let (root, n5, _) = example_tree();
        // 5 → 3 → 1，另外兩條路徑經過 2 到達 4 和 7。
        assert_distance_k(root, n5, 2, &[1, 4, 7]);
    }

    #[test]
    fn case2_single_node() {
        let root = leaf(1);
        assert_distance_k(root.clone(), root, 3, &[]);
    }

    #[test]
    fn zero_distance_returns_only_target() {
        let (root, n5, _) = example_tree();
        assert_distance_k(root, n5, 0, &[5]);
    }

    #[test]
    fn one_step_reaches_parent_and_both_children() {
        let (root, n5, _) = example_tree();
        assert_distance_k(root, n5, 1, &[2, 3, 6]);
    }

    #[test]
    fn target_is_root() {
        let (root, _, _) = example_tree();
        assert_distance_k(root.clone(), root, 2, &[0, 2, 6, 8]);
    }

    #[test]
    fn leaf_reaches_opposite_subtree() {
        let (root, _, n7) = example_tree();
        // 7 → 2 → 5 → 3 → 1 → 0 或 8
        assert_distance_k(root, n7, 5, &[0, 8]);
    }

    #[test]
    fn distance_exceeds_farthest_node() {
        let (root, n5, _) = example_tree();
        assert_distance_k(root, n5, 4, &[]);
    }

    #[test]
    fn right_chain_with_boundary_values() {
        let target = leaf(500);
        let root = node(0, None, node(42, None, target.clone()));
        assert_distance_k(root, target, 2, &[0]);
    }
}
