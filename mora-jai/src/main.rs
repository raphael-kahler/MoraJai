mod mechanics;
mod solver;

use mechanics::*;

fn main() {
    let initial_box = MoraJaiBox::parse("YGY KKK BGB  BKKB");

    let moves = solver::solve_grid(&initial_box);

    print_solution(initial_box, moves);
}

fn print_solution(initial_box: MoraJaiBox, moves: Vec<Position>) {
    let mut grid = initial_box.grid;
    grid.print();

    if moves.is_empty() {
        println!("No solution found");
    } else {
        for tile_pos in &moves {
            grid = grid.press_tile(*tile_pos);
            println!("Press {:?} tile:", tile_pos);
            grid.print();
        }
        println!("Box is solved");
        println!("Solution: {:?}", moves);
    }
}
