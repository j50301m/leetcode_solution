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
    pub fn str2tree_dfs(s: String) -> Option<Rc<RefCell<TreeNode>>> {
        if s.is_empty() {
            return None;
        }
        let mut idx = 0;
        Some(Self::dfs(&s, &mut idx))
    }

    fn dfs(s: &str, idx: &mut usize) -> Rc<RefCell<TreeNode>> {
        let bytes = s.as_bytes();
        let start = *idx;
        while *idx < bytes.len() && !matches!(bytes[*idx], b'(' | b')') {
            *idx += 1;
        }
        let val = s[start..*idx].parse().unwrap();
        let mut node = TreeNode::new(val);

        for child in [&mut node.left, &mut node.right] {
            if bytes.get(*idx) != Some(&b'(') {
                break;
            }
            *idx += 1;
            *child = Some(Self::dfs(s, idx));
            *idx += 1;
        }

        Rc::new(RefCell::new(node))
    }

    pub fn str2tree(s: String) -> Option<Rc<RefCell<TreeNode>>> {
        let bytes = s.as_bytes();

        let mut parents = Vec::new();
        let mut nodes = Vec::new();
        let mut idx = 0usize;
        while idx < bytes.len() {
            match bytes[idx] {
                b'(' => {
                    parents.push(nodes.len() - 1);
                    idx += 1;
                }
                b')' => {
                    let node: TreeNode = nodes.pop().unwrap();
                    let parent_idx = parents.pop().unwrap();
                    let parent = &mut nodes[parent_idx];
                    if parent.left == None {
                        parent.left = Some(Rc::new(RefCell::new(node)));
                    } else {
                        parent.right = Some(Rc::new(RefCell::new(node)));
                    }
                    idx += 1;
                }
                _ => {
                    let mut chars = Vec::new();
                    while idx < bytes.len() && bytes[idx] != b'(' && bytes[idx] != b')' {
                        chars.push(bytes[idx]);
                        idx += 1;
                    }
                    let val = String::from_utf8(chars).unwrap().parse::<i32>().unwrap();
                    nodes.push(TreeNode::new(val));
                }
            }
        }

        if let Some(root) = nodes.pop() {
            return Some(Rc::new(RefCell::new(root)));
        } else {
            return None;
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

    #[test]
    fn parses_nested_left_and_right_subtrees() {
        let expected = node(4, node(2, leaf(3), leaf(1)), node(6, leaf(5), None));
        assert_eq!(Solution::str2tree("4(2(3)(1))(6(5))".to_string()), expected);
    }

    #[test]
    fn parses_single_negative_node() {
        assert_eq!(Solution::str2tree("-42".to_string()), leaf(-42));
    }

    #[test]
    fn returns_none_for_empty_input() {
        assert_eq!(Solution::str2tree(String::new()), None);
    }
}
