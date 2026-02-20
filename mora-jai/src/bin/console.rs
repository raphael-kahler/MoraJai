extern crate mora_jai;

use mora_jai::mechanics::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2  {
        println!("No Mora Jai box provided. Add it as a string parameter in the format like this: \"YGY KKK BGB  BKKB\"")
    }

    let box_string = &args[1];

    // let initial_box = MoraJaiBox::parse("YGY KKK BGB  BKKB");
    // let initial_box = MoraJaiBox::parse("OPO .G. B.B  BBBB");
    let initial_box = MoraJaiBox::parse(box_string);

    let solution = mora_jai::solver::solve_grid(&initial_box);

    print_solution(initial_box, solution);
}

fn print_solution(initial_box: MoraJaiBox, solution: Option<Vec<Position>>) {
    let mut grid = initial_box.grid;
    grid.print();

    match solution {
        None => println!("No solution found"),
        Some(moves) => {
            for tile_pos in &moves {
                grid = grid.press_tile(*tile_pos);
                println!("Press {:?} tile:", tile_pos);
                grid.print();
            }
            println!("Box is solved");
            println!("Solution: {:?}", moves);
        }
    }
}
