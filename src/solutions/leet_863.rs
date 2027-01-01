// // Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }

// impl TreeNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         TreeNode {
//             val,
//             left: None,
//             right: None,
//         }
//     }
// }

// struct Solution {}

// use std::cell::RefCell;
// use std::rc::Rc;
// impl Solution {
//     pub fn distance_k(
//         root: Option<Rc<RefCell<TreeNode>>>,
//         target: Option<Rc<RefCell<TreeNode>>>,
//         k: i32,
//     ) -> Vec<i32> {
//         let mut graph = vec![Vec::new(); 501];
//         Self::dfs(root, &mut graph);
//     }

//     fn dfs(node: Option<Rc<RefCell<TreeNode>>>, graph: &mut Vec<Vec<usize>>) {
//         let Some(node) = node else {
//             return;
//         };

//         let (val, left, right) = {
//             let n = node.borrow();
//             (n.val as usize, n.left.clone(), n.right.clone())
//         };

//         if let Some(l) = left {
//             let l_val = l.borrow().val as usize;
//             graph[val].push(l_val);
//             graph[l_val].push(val);
//             Self::dfs(Some(l), graph);
//         }

//         if let Some(r) = right {
//             let r_val = r.borrow().val as usize;
//             graph[val].push(r_val);
//             graph[r_val].push(val);
//             Self::dfs(Some(r), graph);
//         }
//     }
// }
