use std::collections::{HashMap, VecDeque};

use crate::mechanics::*;

/// A node in the grid solution search graph.
struct Node {
    /// Whether the current grid node is a solved grid.
    is_solution: bool,
    /// The parent that lead to the current grid, or None for the node of the initial state.
    parent: Option<Predecessor>,
    /// The distance of this node from the root. I.e. the number of moves needed to reach this grid state.
    distance: usize
}

/// The predecessor grid and button press that lead to another grid state.
struct Predecessor {
    /// The predecessor grid.
    grid: Grid,
    /// The button pressed on the predecessor grid.
    button: Position,
}

/// Check for known conditions where the Mora Jai box is impossible to solve.
fn is_impossible_to_solve(initial_box: &MoraJaiBox) -> bool {
    if !initial_box.corners.is_fully_set() {
        return true;
    }

    false
}

/// Find the moves needed to solve a Mora Jai box.
pub fn solve_grid(initial_box: &MoraJaiBox) -> Option<Vec<Position>> {
    if is_impossible_to_solve(initial_box) {
        return None;
    }

    let graph = create_graph(initial_box, true);
    let solutions = graph.iter().filter(|(_, node)| node.is_solution);

    println!("Number of grid states: {}", graph.len());
    println!("Number of solutions: {}", solutions.count());

    let min_solution = graph.iter()
        .filter(|(_, node)| node.is_solution)
        .min_by(|x,y| x.1.distance.cmp(&y.1.distance));

    Some(get_solution_path(&graph, min_solution))
}

pub fn get_all_solutions(initial_box: &MoraJaiBox) -> Option<Vec<Vec<Position>>> {
    if is_impossible_to_solve(initial_box) {
        return None;
    }

    let graph = create_graph(initial_box, false);

    let solutions = graph.iter()
        .filter(|(_, node)| node.is_solution)
        .map(|s| get_solution_path(&graph, Some(s)))
        .collect();

    Some(solutions)
}

fn get_solution_path(graph: &HashMap<Grid, Node>, min_solution: Option<(&Grid, &Node)>) -> Vec<Position> {
    let mut path = Vec::new();

    if let Some((grid, _)) = min_solution {
        let mut parent = Some(grid.clone());
        while let Some(grid) = parent {
            let node = &graph[&grid];
            if let Some(predecessor) = &node.parent {
                path.push(predecessor.button);
                parent = Some(predecessor.grid.clone());
            } else {
                parent = None;
            }
        }
    }

    path.reverse();
    path
}

/// Generate a graph of all reachable grid states from the starting state.
fn create_graph(initial_box: &MoraJaiBox, greedy: bool) -> HashMap<Grid, Node> {
    let mut graph: HashMap<Grid, Node> = HashMap::new();
    graph.insert(initial_box.grid.clone(), Node{
        is_solution: initial_box.grid.is_solution(&initial_box.corners),
        parent: None,
        distance: 0,
    });

    let mut queue = VecDeque::from([initial_box.grid.clone()]);

    while let Some(cur_grid) = queue.pop_front() {
        let cur_distance = graph[&cur_grid].distance;
        for idx in 0..9 {
            let position = Position::from_index(idx);
            let result = cur_grid.press_tile(position);
            let is_solution = result.is_solution(&initial_box.corners);

            if !graph.contains_key(&result) && result != cur_grid {
                queue.push_back(result.clone());

                let node = Node {
                    is_solution,
                    parent: Some(Predecessor { grid: cur_grid.clone(), button: position }),
                    distance: cur_distance + 1,
                };
                graph.insert(result, node);
            }

            if greedy && is_solution {
                return graph;
            }
        }
    }

    graph
}
