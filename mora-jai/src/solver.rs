use std::collections::{HashMap, VecDeque};

use crate::mechanics::*;

struct Node {
    is_solution: bool,
    parent: Option<(Grid, usize)>,
    distance: usize,
    edges: Vec<Edge>,
}

struct Edge {
    button: usize,
    result: Grid, // todo: use reference instead?
}

pub fn solve_grid(initial_box: &MoraJaiBox) -> Vec<usize> {
    let graph = create_graph(initial_box);
    let solutions = graph.iter().filter(|(_, node)| node.is_solution);

    println!("Number of grid states: {}", graph.len());
    println!("Number of solutions: {}", solutions.count());

    let min_solution = graph.iter()
        .filter(|(_, node)| node.is_solution)
        .min_by(|x,y| x.1.distance.cmp(&y.1.distance));

    let mut path = Vec::new();

    if let Some((grid, _)) = min_solution {
        let mut parent = Some(grid.clone());
        while let Some(grid) = parent {
            let node = &graph[&grid];
            if let Some((parent_grid, idx)) = &node.parent {
                path.push(*idx);
                parent = Some(parent_grid.clone());
            } else {
                parent = None;
            }
        }
    }

    path.reverse();

    path
}

fn create_graph(initial_box: &MoraJaiBox) -> HashMap<Grid, Node> {
    let mut graph: HashMap<Grid, Node> = HashMap::new();
    graph.insert(initial_box.grid.clone(), Node{
        is_solution: initial_box.grid.is_solution(&initial_box.corners),
        parent: None,
        distance: 0,
        edges: Vec::new(),
    });

    let mut queue = VecDeque::from([initial_box.grid.clone()]);

    while let Some(cur_grid) = queue.pop_front() {
        let cur_distance = graph[&cur_grid].distance;
        let mut edges = Vec::new();
        for idx in 0..9 {
            let result = cur_grid.press_tile(idx);
            let is_solution = result.is_solution(&initial_box.corners);
            edges.push(Edge { button: idx, result: result.clone() });

            if !graph.contains_key(&result) && result != cur_grid {
                queue.push_back(result.clone());

                let node = Node {
                    is_solution,
                    parent: Some((cur_grid.clone(), idx)),
                    distance: cur_distance + 1,
                    edges: Vec::new(),
                };
                graph.insert(result, node);
            }
        }

        if let Some(node) = graph.get_mut(&cur_grid) {
            node.edges = edges;
        }
    }

    graph
}
