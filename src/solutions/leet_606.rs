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
    pub fn tree2str(root: Option<Rc<RefCell<TreeNode>>>) -> String {
        Self::dfs(root)
    }

    fn dfs(parent: Option<Rc<RefCell<TreeNode>>>) -> String {
        let Some(p) = parent else {
            return String::new();
        };

        let (left, right, val) = {
            let n = p.borrow();
            (n.left.clone(), n.right.clone(), n.val)
        };

        let mut result = val.to_string();
        if left.is_some() || right.is_some() {
            let s = Self::dfs(left);
            result = format!("{}({})", result, s);
        }
        if right.is_some() {
            let s = Self::dfs(right);
            result = format!("{}({})", result, s);
        }

        result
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

    #[test]
    fn serializes_single_negative_node() {
        assert_eq!(Solution::tree2str(leaf(-42)), "-42");
    }

    #[test]
    fn omits_empty_right_subtree() {
        let root = node(1, node(2, leaf(4), None), leaf(3));
        assert_eq!(Solution::tree2str(root), "1(2(4))(3)");
    }

    #[test]
    fn keeps_empty_left_subtree_before_right_child() {
        let root = node(1, node(2, None, leaf(4)), leaf(3));
        assert_eq!(Solution::tree2str(root), "1(2()(4))(3)");
    }
}
