use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();
    let n = tokens.next().unwrap().parse::<usize>().unwrap();
    let m = tokens.next().unwrap().parse::<usize>().unwrap();

    let mut graph = vec![Vec::new(); n + 1];
    let mut balance = vec![0; n + 1];
    for edge_id in 0..m {
        let node1 = tokens.next().unwrap().parse::<usize>().unwrap();
        let node2 = tokens.next().unwrap().parse::<usize>().unwrap();
        graph[node1].push((node2, edge_id));
        graph[node2].push((node1, edge_id));
        balance[node1] += 1;
        balance[node2] += 1;
    }
    if balance.iter().any(|&x| x % 2 != 0) {
        println!("IMPOSSIBLE");
        return;
    }

    let mut stack = vec![1usize];
    let mut used_edges = vec![false; m];
    let mut reverse_paths = Vec::new();
    while let Some(&node) = stack.last() {
        match graph[node].pop() {
            Some((next_node, edge_id)) if !used_edges[edge_id] => {
                used_edges[edge_id] = true;
                stack.push(next_node);
            }
            Some(_) => {}
            None => {
                reverse_paths.push(node);
                stack.pop();
            }
        }
    }

    if reverse_paths.len() != m + 1 {
        println!("IMPOSSIBLE");
        return;
    }

    reverse_paths.reverse();
    let ans = reverse_paths
        .into_iter()
        .map(|n| n.to_string())
        .collect::<Vec<String>>();
    println!("{}", ans.join(" "));
}
