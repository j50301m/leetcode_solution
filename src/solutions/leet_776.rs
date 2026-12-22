struct Solution {}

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
use std::rc::Rc;
impl Solution {
    pub fn split_bst(
        root: Option<Rc<RefCell<TreeNode>>>,
        target: i32,
    ) -> Vec<Option<Rc<RefCell<TreeNode>>>> {
        let (left, right) = Self::split(root, target);
        vec![left, right]
    }

    fn split(
        node: Option<Rc<RefCell<TreeNode>>>,
        target: i32,
    ) -> (Option<Rc<RefCell<TreeNode>>>, Option<Rc<RefCell<TreeNode>>>) {
        let Some(node) = node else {
            return (None, None);
        };

        if node.borrow().val <= target {
            let right = node.borrow_mut().right.take();
            let (left_child, right_child) = Self::split(right, target);
            node.borrow_mut().right = left_child;
            (Some(node), right_child)
        } else {
            let left = node.borrow_mut().left.take();
            let (left_child, right_child) = Self::split(left, target);
            node.borrow_mut().left = right_child;
            (left_child, Some(node))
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

    //       4
    //     /   \
    //    2     6
    //   / \   / \
    //  1   3 5   7
    fn example_tree() -> Link {
        node(4, node(2, leaf(1), leaf(3)), node(6, leaf(5), leaf(7)))
    }

    #[test]
    fn case1_leetcode_example() {
        let answer = Solution::split_bst(example_tree(), 2);
        let expected = vec![
            node(2, leaf(1), None),
            node(4, leaf(3), node(6, leaf(5), leaf(7))),
        ];
        assert_eq!(answer, expected);
    }

    #[test]
    fn case2_single_node() {
        assert_eq!(Solution::split_bst(leaf(1), 1), vec![leaf(1), None]);
    }

    #[test]
    fn case3_target_is_root() {
        let answer = Solution::split_bst(example_tree(), 4);
        let expected = vec![
            node(4, node(2, leaf(1), leaf(3)), None),
            node(6, leaf(5), leaf(7)),
        ];
        assert_eq!(answer, expected);
    }

    #[test]
    fn case4_target_not_in_tree() {
        let root = node(4, leaf(2), leaf(6));
        let answer = Solution::split_bst(root, 3);
        let expected = vec![leaf(2), node(4, None, leaf(6))];
        assert_eq!(answer, expected);
    }

    #[test]
    fn case5_target_smaller_than_all() {
        assert_eq!(
            Solution::split_bst(example_tree(), 0),
            vec![None, example_tree()]
        );
    }

    #[test]
    fn case6_target_larger_than_all() {
        assert_eq!(
            Solution::split_bst(example_tree(), 8),
            vec![example_tree(), None]
        );
    }

    #[test]
    fn case7_cut_deep_in_right_side() {
        let answer = Solution::split_bst(example_tree(), 5);
        let expected = vec![
            node(4, node(2, leaf(1), leaf(3)), leaf(5)),
            node(6, None, leaf(7)),
        ];
        assert_eq!(answer, expected);
    }
}
