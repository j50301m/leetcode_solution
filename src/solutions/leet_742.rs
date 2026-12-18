struct Solution {}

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

const LOG: usize = 11;
impl Solution {
    pub fn find_closest_leaf(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        let Some(root) = root else {
            return -1;
        };

        let k = k as usize;
        let mut parents = HashMap::new();
        let mut leaves = Vec::new();
        let mut layers = HashMap::new();
        let mut max_num = 0;
        Self::dfs(
            root,
            1,
            &mut parents,
            &mut leaves,
            &mut layers,
            &mut max_num,
        );
        let ancestors = Self::build_ancestor_map(max_num + 1, &mut parents);

        let mut min_cost = usize::MAX;
        let mut ans = i32::MAX;
        for &leaf in leaves.iter() {
            let cost = Self::find_min_path(&ancestors, &layers, leaf, k);
            if cost < min_cost {
                min_cost = cost;
                ans = leaf as i32;
            }
        }

        ans
    }

    fn dfs(
        node: Rc<RefCell<TreeNode>>,
        curr_layer: usize,
        parents: &mut HashMap<usize, usize>,
        leaf: &mut Vec<usize>,
        layers: &mut HashMap<usize, usize>,
        max_num: &mut usize,
    ) {
        let (left, right, val) = {
            let n = node.borrow();
            (n.left.clone(), n.right.clone(), n.val as usize)
        };

        layers.insert(val, curr_layer);
        *max_num = (*max_num).max(val);

        if right.is_none() && left.is_none() {
            leaf.push(val);
            return;
        }

        if let Some(left) = left {
            parents.insert(left.borrow().val as usize, val);
            Self::dfs(left, curr_layer + 1, parents, leaf, layers, max_num);
        }

        if let Some(right) = right {
            parents.insert(right.borrow().val as usize, val);
            Self::dfs(right, curr_layer + 1, parents, leaf, layers, max_num);
        }
    }

    fn build_ancestor_map(n: usize, parents: &mut HashMap<usize, usize>) -> Vec<Vec<usize>> {
        let mut map = vec![vec![0; n + 1]; LOG];
        for (&child, &parent) in parents.iter() {
            map[0][child] = parent;
        }

        for i in 1..LOG {
            for j in 0..n {
                let half_way = map[i - 1][j];
                map[i][j] = map[i - 1][half_way];
            }
        }

        map
    }

    fn find_min_path(
        parent_map: &Vec<Vec<usize>>,
        layers: &HashMap<usize, usize>,
        mut a: usize,
        mut b: usize,
    ) -> usize {
        if layers[&a] > layers[&b] {
            std::mem::swap(&mut a, &mut b);
        }

        let gap = layers[&b] - layers[&a];
        for i in (0..LOG).rev() {
            if (gap >> i) & 1 == 1 {
                b = parent_map[i][b];
            }
        }

        if a == b {
            return gap;
        }

        let mut cost = 0;
        while a != b {
            a = parent_map[0][a];
            b = parent_map[0][b];
            cost += 2;
        }

        gap + cost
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

    //         1
    //        / \
    //       2   3
    //      /
    //     4
    //    /
    //   5
    //  /
    // 6
    fn example_tree() -> Link {
        let n5 = node(5, leaf(6), None);
        let n4 = node(4, n5, None);
        node(1, node(2, n4, None), leaf(3))
    }

    #[test]
    fn case1_equidistant_leaves() {
        let root = node(1, leaf(3), leaf(2));
        let answer = Solution::find_closest_leaf(root, 1);
        assert!(matches!(answer, 2 | 3), "expected 2 or 3, got {answer}");
    }

    #[test]
    fn case2_single_node() {
        assert_eq!(Solution::find_closest_leaf(leaf(1), 1), 1);
    }

    #[test]
    fn case3_closest_leaf_via_parent() {
        // 2 → 1 → 3 只走 2 步，2 → 4 → 5 → 6 要走 3 步。
        assert_eq!(Solution::find_closest_leaf(example_tree(), 2), 3);
    }

    #[test]
    fn case4_target_is_already_a_leaf() {
        assert_eq!(Solution::find_closest_leaf(example_tree(), 6), 6);
    }

    #[test]
    fn case5_closest_leaf_in_subtree() {
        // 4 → 5 → 6 比 4 → 2 → 1 → 3 近。
        assert_eq!(Solution::find_closest_leaf(example_tree(), 4), 6);
    }

    #[test]
    fn case6_right_chain_with_sparse_values() {
        // 42 → 7 → 1000，只有 1000 是葉節點。
        let root = node(42, None, node(7, None, leaf(1000)));
        assert_eq!(Solution::find_closest_leaf(root, 42), 1000);
    }

    #[test]
    fn case7_closest_leaf_via_grandparent() {
        // 3 → 2 → 1 → 8 比 3 → 4 → 5 → 6 → 7 近。
        let n5 = node(5, node(6, leaf(7), None), None);
        let n3 = node(3, node(4, n5, None), None);
        let root = node(1, node(2, n3, None), leaf(8));
        assert_eq!(Solution::find_closest_leaf(root, 3), 8);
    }
}
