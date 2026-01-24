#[derive(PartialEq, Eq)]
pub enum Color {
    Gray,
    Black,
    Green,
    Pink,
    Yellow,
    Violet,
    White,
    Red,
    Orange,
    Blue,
}

pub struct Box {
    grid: Grid,
    corners: Corners,
}

impl Box {
    pub fn new(grid: Grid, corners: Corners) -> Self {
        Box { grid, corners }
    }
}

pub struct Corners {
    top_left: Color,
    top_right: Color,
    bottom_left: Color,
    bottom_right: Color,
}

pub struct Grid {
    buttons: [Color; 9],
}

impl Grid {
    pub fn is_solution(&self, corners: &Corners) -> bool {
        self.buttons[0] == corners.top_left
            && self.buttons[2] == corners.top_right
            && self.buttons[6] == corners.bottom_left
            && self.buttons[8] == corners.bottom_right
    }
}

fn main() {
    let initial_box = Box::new(
        Grid {
            buttons: [
                Color::Pink,
                Color::Gray,
                Color::Gray,
                Color::Gray,
                Color::Yellow,
                Color::Yellow,
                Color::Gray,
                Color::Yellow,
                Color::Yellow,
            ],
        },
        Corners {
            top_left: Color::Yellow,
            top_right: Color::Yellow,
            bottom_left: Color::Yellow,
            bottom_right: Color::Yellow,
        },
    );

    let solved = initial_box.grid.is_solution(&initial_box.corners);

    println!("Box is solved: {}", solved);
}
