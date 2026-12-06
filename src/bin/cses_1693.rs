use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_whitespace();
    let n = tokens.next().unwrap().parse::<usize>().unwrap();
    let m = tokens.next().unwrap().parse::<usize>().unwrap();

    let mut graph = vec![Vec::new(); n + 1];
    let mut balance = vec![0; n + 1];
    for _ in 0..m {
        let from = tokens.next().unwrap().parse::<usize>().unwrap();
        let to = tokens.next().unwrap().parse::<usize>().unwrap();
        graph[from].push(to);
        balance[from] -= 1;
        balance[to] += 1;
    }
    if balance[1] != -1 || balance[n] != 1 || balance[2..n].iter().any(|&diff| diff != 0) {
        println!("IMPOSSIBLE");
        return;
    }

    if let Some(path) = solve(graph) {
        let nodes = path
            .into_iter()
            .map(|n| n.to_string())
            .collect::<Vec<String>>();
        println!("{}", nodes.join(" "));
    } else {
        println!("IMPOSSIBLE");
    }
}

fn solve(mut graph: Vec<Vec<usize>>) -> Option<Vec<usize>> {
    let mut stack = vec![1usize];
    let mut reverse_paths = Vec::new();
    while let Some(&node) = stack.last() {
        if let Some(next) = graph.get_mut(node).and_then(Vec::pop) {
            stack.push(next);
        } else {
            stack.pop();
            reverse_paths.push(node);
        }
    }

    if graph.iter().any(|neighbors| !neighbors.is_empty()) {
        return None;
    }

    reverse_paths.reverse();
    Some(reverse_paths)
}
