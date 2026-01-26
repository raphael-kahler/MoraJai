use std::collections::{HashMap, VecDeque};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    /// No effect.
    Gray,
    /// Rotate row right by 1.
    Black,
    /// Swap with tile on opposite end.
    Green,
    /// Rotate neighbors clockwise.
    Pink,
    /// Move tile up.
    Yellow,
    /// Move tile down.
    Violet,
    /// Switch neighboring gray tiles to own color, then switch self to gray.
    White,
    /// Turn black tiles red, then turn white tiles black.
    Red,
    /// Change color to be same as majority of neighbors.
    Orange,
    /// Copies ability of middle tile.
    Blue,
}

pub enum Position {
    TopLeft = 0,
    TopMiddle = 1,
    TopRight = 2,
    CenterLeft = 3,
    CenterMiddle = 4,
    CenterRight = 5,
    BottomLeft = 6,
    BottomMiddle = 7,
    BottomRight = 8,
}

impl Color {
    pub fn get_display_char(&self) -> char {
        match self {
            Color::Gray => '.',
            Color::Black => 'K',
            Color::Green => 'G',
            Color::Pink => 'P',
            Color::Yellow => 'Y',
            Color::Violet => 'V',
            Color::White => 'W',
            Color::Red => 'R',
            Color::Orange => 'O',
            Color::Blue => 'B',
        }
    }

    /// Parse a character into a Color.
    /// Color | Character
    /// ----- | ---------
    /// Gray | .
    /// Black | K
    /// Green | G
    /// Pink | P
    /// Yellow | Y
    /// Violet | V
    /// White | W
    /// Red | R
    /// Orange | O
    /// Blue | B
    ///
    /// # Panics
    ///
    /// Will panic if the provided character is not one of the valid color characters.
    pub fn parse(c: char) -> Self {
        match c {
            '.' => Color::Gray,
            'K' => Color::Black,
            'G' => Color::Green,
            'P' => Color::Pink,
            'Y' => Color::Yellow,
            'V' => Color::Violet,
            'W' => Color::White,
            'R' => Color::Red,
            'O' => Color::Orange,
            'B' => Color::Blue,
            _ => panic!("Invalid color character {c}"),
        }
    }
}

pub struct MoraJaiBox {
    grid: Grid,
    corners: Corners,
}

impl MoraJaiBox {
    pub fn new(grid: Grid, corners: Corners) -> Self {
        MoraJaiBox { grid, corners }
    }
}

pub struct Corners {
    top_left: Color,
    top_right: Color,
    bottom_left: Color,
    bottom_right: Color,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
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

    pub fn press_tile(&self, idx: usize) -> Grid {
        let mut color = self.buttons[idx];
        if color == Color::Blue {
            color = self.buttons[Position::CenterMiddle as usize];
        }

        let mut copy = self.copy();
        copy.apply_color_effect(idx, color);
        copy
    }

    fn apply_color_effect(&mut self, idx: usize, color: Color) {
        match color {
            Color::Black => self.rotate_row_right(idx / 3),
            Color::Green => self.mirror_tile(idx),
            Color::Pink => self.rotate_around(idx),
            Color::Yellow => self.move_tile_up(idx),
            Color::Violet => self.move_tile_down(idx),
            Color::White => self.color_grays(idx, Color::White),
            Color::Red => self.color_blacks(),
            Color::Orange => self.recolor_to_neighbors(idx),
            _ => {}
        }
    }

    /// Swap the tile with the tile above it.
    fn move_tile_up(&mut self, idx: usize) {
        if idx >= 3 {
            self.swap_tiles(idx, idx - 3);
        }
    }

    /// Swap the tile with the tile below it.
    fn move_tile_down(&mut self, idx: usize) {
        if idx < 6 {
            self.swap_tiles(idx, idx + 3);
        }
    }

    /// Swap the tile with the tile on its left.
    fn move_tile_left(&mut self, idx: usize) {
        if !idx.is_multiple_of(3) {
            self.swap_tiles(idx, idx - 1);
        }
    }

    /// Rotate the tiles in the row to the right.
    fn rotate_row_right(&mut self, row: usize) {
        self.move_tile_left(3 * row + 2);
        self.move_tile_left(3 * row + 1);
    }

    /// Rotate the neighboring tiles clockwise around the selected tile.
    fn rotate_around(&mut self, idx: usize) {
        match idx {
            0 => {
                self.swap_tiles(3, 4);
                self.swap_tiles(4, 1);
            }
            1 => {
                self.swap_tiles(0, 3);
                self.swap_tiles(3, 4);
                self.swap_tiles(4, 5);
                self.swap_tiles(5, 2);
            }
            2 => {
                self.swap_tiles(1, 4);
                self.swap_tiles(4, 5);
            }
            3 => {
                self.swap_tiles(6, 7);
                self.swap_tiles(7, 4);
                self.swap_tiles(4, 1);
                self.swap_tiles(1, 0);
            }
            4 => {
                self.swap_tiles(0, 3);
                self.swap_tiles(3, 6);
                self.swap_tiles(6, 7);
                self.swap_tiles(7, 8);
                self.swap_tiles(8, 5);
                self.swap_tiles(5, 2);
                self.swap_tiles(2, 1);
            }
            5 => {
                self.swap_tiles(2, 1);
                self.swap_tiles(1, 4);
                self.swap_tiles(4, 7);
                self.swap_tiles(7, 8);
            }
            6 => {
                self.swap_tiles(7, 4);
                self.swap_tiles(4, 3);
            }
            7 => {
                self.swap_tiles(8, 5);
                self.swap_tiles(5, 4);
                self.swap_tiles(4, 3);
                self.swap_tiles(3, 6);
            }
            8 => {
                self.swap_tiles(5, 4);
                self.swap_tiles(4, 7);
            }
            _ => {}
        }
    }

    /// Swap the tile with the one on the opposite side of the grid.
    fn mirror_tile(&mut self, idx: usize) {
        match idx {
            0 => self.swap_tiles(0, 8),
            1 => self.swap_tiles(1, 7),
            2 => self.swap_tiles(2, 6),
            3 => self.swap_tiles(3, 5),
            5 => self.swap_tiles(3, 5),
            6 => self.swap_tiles(2, 6),
            7 => self.swap_tiles(1, 7),
            8 => self.swap_tiles(0, 8),
            _ => {}
        }
    }

    /// Turn neighbors into specified color, then turn selected index Gray.
    fn color_grays(&mut self, idx: usize, color: Color) {
        if idx >= 3 && self.buttons[idx - 3] == Color::Gray {
            self.buttons[idx - 3] = color;
        }
        if idx < 6 && self.buttons[idx + 3] == Color::Gray {
            self.buttons[idx + 3] = color;
        }
        if !idx.is_multiple_of(3) && self.buttons[idx - 1] == Color::Gray {
            self.buttons[idx - 1] = color;
        }
        if !(idx + 1).is_multiple_of(3) && self.buttons[idx + 1] == Color::Gray {
            self.buttons[idx + 1] = color;
        }
        self.buttons[idx] = Color::Gray;
    }

    /// Turn all black tiles red, then turn all white tiles black.
    fn color_blacks(&mut self) {
        for color in self.buttons.iter_mut() {
            if *color == Color::Black {
                *color = Color::Red;
            }
        }
        for color in self.buttons.iter_mut() {
            if *color == Color::White {
                *color = Color::Black;
            }
        }
    }

    /// Change the specified tile to the color that matches the majority of its neighbors.
    /// A tile can have between 2 and 4 neighbors,
    /// and the majority has to be at least 2 tiles of the same color.
    fn recolor_to_neighbors(&mut self, idx: usize) {
        if let Some(color) = self.get_neighbor_majority_color(idx) {
            self.buttons[idx] = color;
        }
    }

    /// Determine the majority color of the neighbors.
    /// Returns [None] if there is no majority.
    fn get_neighbor_majority_color(&self, idx: usize) -> Option<Color> {
        let mut color_counts = [0; 10];

        for (pos, color) in self.buttons.iter().enumerate() {
            if Self::are_neighbors(pos, idx) {
                color_counts[*color as usize] += 1;
            }
        }

        let mut majority_count = 0;
        let mut majority_color: Option<Color> = None;

        for (color_idx, count) in color_counts.iter().enumerate() {
            if *count >= 2 {
                if majority_count < 2 {
                    let color: Color = unsafe { std::mem::transmute(color_idx as u8) };
                    majority_color = Some(color);
                    majority_count = *count;
                } else {
                    // if two neighboring colors with count of 2, then there can't be a majority
                    return None;
                }
            }
        }

        majority_color
    }

    fn are_neighbors(a: usize, b: usize) -> bool {
        (a == b + 3) || (a == b + 1) || (a + 1 == b) || (a + 3 == b)
    }

    /// Swap the colors of two tiles on the grid.
    fn swap_tiles(&mut self, a: usize, b: usize) {
        self.buttons.swap(a, b);
    }

    pub fn copy(&self) -> Grid {
        Grid {
            buttons: self.buttons,
        }
    }

    /// Parse a string into a 3x3 grid.
    /// The string is expected to consist of 9 color characters (see [Color::parse]), with optional spaces.
    pub fn parse(grid_string: &str) -> Self {
        let mut buttons = [Color::Gray; 9];
        let mut idx = 0;

        for c in grid_string.chars() {
            if c == ' ' {
                continue;
            }

            if idx >= 9 {
                panic!("More than 9 entries in grid string {grid_string}");
            }

            buttons[idx] = Color::parse(c);
            idx += 1;
        }

        if idx < 8 {
            panic!("Fewer than 9 entries in grid string {grid_string}");
        }

        Grid { buttons }
    }

    pub fn print(&self) {
        println!(
            "{} {} {}\n{} {} {}\n{} {} {}",
            self.buttons[0].get_display_char(),
            self.buttons[1].get_display_char(),
            self.buttons[2].get_display_char(),
            self.buttons[3].get_display_char(),
            self.buttons[4].get_display_char(),
            self.buttons[5].get_display_char(),
            self.buttons[6].get_display_char(),
            self.buttons[7].get_display_char(),
            self.buttons[8].get_display_char(),
        )
    }
}

// impl std::fmt::Debug for Grid {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!()
//         format!(f, ) .debug_struct("Grid").field("buttons", &self.buttons).finish()
//     }
// }

pub struct Node {
    is_solution: bool,
    parent: Option<(Grid, usize)>,
    distance: usize,
    edges: Vec<Edge>,
}

pub struct Edge {
    button: usize,
    result: Grid, // todo: use reference instead?
}

fn solve_grid(initial_box: &MoraJaiBox) -> Vec<usize> {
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

fn main() {
    let initial_box = MoraJaiBox::new(
        Grid::parse("YGY KKK BGB"),
        Corners {
            top_left: Color::Blue,
            top_right: Color::Black,
            bottom_left: Color::Black,
            bottom_right: Color::Blue,
        },
    );

    // let moves = [6, 6, 6, 6, 2, 7, 4, 6, 3];
    let moves = solve_grid(&initial_box);

    let mut grid = initial_box.grid;
    grid.print();

    if moves.is_empty() {
        println!("No solution found");
    } else {
        for tile_idx in &moves {
            grid = grid.press_tile(*tile_idx);
            println!("Press tile {}:", tile_idx);
            grid.print();
        }
        println!("Box is solved");
        println!("Solution: {:?}", moves);
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;

    #[rstest]
    #[case::top_middle(1, Color::White, Grid::parse("W.W WWW .B."))]
    #[case::center_left(3, Color::White, Grid::parse("WW. .WW WB."))]
    #[case::center_right(5, Color::White, Grid::parse(".WW WW. .BW"))]
    #[case::bottom_middle(7, Color::Blue, Grid::parse(".W. WBW B.B"))]
    fn color_grays_centers(#[case] idx: usize, #[case] color: Color, #[case] expected: Grid) {
        let mut grid = Grid::parse(".W. W.W .B.");
        grid.color_grays(idx, color);
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::top_left(0, Color::White, Grid::parse(".WW WB. W.W"))]
    #[case::top_left(2, Color::White, Grid::parse("WW. .BW W.W"))]
    #[case::top_left(4, Color::Blue, Grid::parse("WBW B.B WBW"))]
    #[case::top_left(6, Color::White, Grid::parse("W.W WB. .WW"))]
    #[case::top_left(8, Color::White, Grid::parse("W.W .BW WW."))]
    fn color_grays_diagonals(#[case] idx: usize, #[case] color: Color, #[case] expected: Grid) {
        let mut grid = Grid::parse("W.W .B. W.W");
        grid.color_grays(idx, color);
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::no_black(Grid::parse("RWO BWR ORW"), Grid::parse("RKO BKR ORK"))]
    #[case::no_white(Grid::parse("RKO BKR ORK"), Grid::parse("RRO BRR ORR"))]
    #[case::white_and_black(Grid::parse("RKW WKR WRK"), Grid::parse("RRK KRR KRR"))]
    fn color_blacks(#[case] mut grid: Grid, #[case] expected: Grid) {
        grid.color_blacks();
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::top_left(0, Grid::parse("BGP YVW ROK"))]
    #[case::top_middle(1, Grid::parse("KOP YVW RGB"))]
    #[case::top_right(2, Grid::parse("KGR YVW POB"))]
    #[case::center_left(3, Grid::parse("KGP WVY ROB"))]
    #[case::center_middle(4, Grid::parse("KGP YVW ROB"))]
    #[case::center_right(5, Grid::parse("KGP WVY ROB"))]
    #[case::bottom_left(6, Grid::parse("KGR YVW POB"))]
    #[case::bottom_middle(7, Grid::parse("KOP YVW RGB"))]
    #[case::bottom_right(8, Grid::parse("BGP YVW ROK"))]

    fn mirror_tile(#[case] idx: usize, #[case] expected: Grid) {
        let mut grid = Grid::parse("KGP YVW ROB");
        grid.mirror_tile(idx);
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::top_left(0, Grid::parse("KGP YVW ROB"))]
    #[case::top_middle(1, Grid::parse("KGP YVW ROB"))]
    #[case::top_right(2, Grid::parse("KGP YVW ROB"))]
    #[case::center_left(3, Grid::parse("YGP KVW ROB"))]
    #[case::center_middle(4, Grid::parse("KVP YGW ROB"))]
    #[case::center_right(5, Grid::parse("KGW YVP ROB"))]
    #[case::bottom_left(6, Grid::parse("KGP RVW YOB"))]
    #[case::bottom_middle(7, Grid::parse("KGP YOW RVB"))]
    #[case::bottom_right(8, Grid::parse("KGP YVB ROW"))]

    fn move_tile_up(#[case] idx: usize, #[case] expected: Grid) {
        let mut grid = Grid::parse("KGP YVW ROB");
        grid.move_tile_up(idx);
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::top_left(0, Grid::parse("YGP KVW ROB"))]
    #[case::top_middle(1, Grid::parse("KVP YGW ROB"))]
    #[case::top_right(2, Grid::parse("KGW YVP ROB"))]
    #[case::center_left(3, Grid::parse("KGP RVW YOB"))]
    #[case::center_middle(4, Grid::parse("KGP YOW RVB"))]
    #[case::center_right(5, Grid::parse("KGP YVB ROW"))]
    #[case::bottom_left(6, Grid::parse("KGP YVW ROB"))]
    #[case::bottom_middle(7, Grid::parse("KGP YVW ROB"))]
    #[case::bottom_right(8, Grid::parse("KGP YVW ROB"))]

    fn move_tile_down(#[case] idx: usize, #[case] expected: Grid) {
        let mut grid = Grid::parse("KGP YVW ROB");
        grid.move_tile_down(idx);
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::top_row(0, Grid::parse("PKG YVW ROB"))]
    #[case::center_row(1, Grid::parse("KGP WYV ROB"))]
    #[case::bottom_row(2, Grid::parse("KGP YVW BRO"))]
    fn rotate_row_right(#[case] row: usize, #[case] expected: Grid) {
        let mut grid = Grid::parse("KGP YVW ROB");
        grid.rotate_row_right(row);
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::top_left(0, Grid::parse("KYP VGW ROB"))]
    #[case::top_middle(1, Grid::parse("YGK VWP ROB"))]
    #[case::top_right(2, Grid::parse("KVP YWG ROB"))]
    #[case::center_left(3, Grid::parse("RKP YGW OVB"))]
    #[case::center_middle(4, Grid::parse("YKG RVP OBW"))]
    #[case::center_right(5, Grid::parse("KVG YOW RBP"))]
    #[case::bottom_left(6, Grid::parse("KGP OYW RVB"))]
    #[case::bottom_middle(7, Grid::parse("KGP RYV BOW"))]
    #[case::bottom_right(8, Grid::parse("KGP YOV RWB"))]
    fn rotate_around(#[case] idx: usize, #[case] expected: Grid) {
        let mut grid = Grid::parse("KGP YVW ROB");
        grid.rotate_around(idx);
        assert_eq!(expected, grid);
    }

    #[rstest]
    #[case::top_left_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::TopLeft,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::top_left_has_majority(
        Grid::parse("KYP YGW ROB"),
        Position::TopLeft,
        Grid::parse("YYP YGW ROB")
    )]
    #[case::top_middle_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::TopMiddle,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::top_middle_has_majority(
        Grid::parse("KYP VKW ROB"),
        Position::TopMiddle,
        Grid::parse("KKP VKW ROB")
    )]
    #[case::top_right_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::TopRight,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::top_right_has_majority(
        Grid::parse("KWP VGW ROB"),
        Position::TopRight,
        Grid::parse("KWW VGW ROB")
    )]
    #[case::center_left_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::CenterLeft,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::center_left_has_majority(
        Grid::parse("GYP VGW ROB"),
        Position::CenterLeft,
        Grid::parse("GYP GGW ROB")
    )]
    #[case::center_middle_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::CenterMiddle,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::center_middle_has_majority(
        Grid::parse("KYP VGW RWB"),
        Position::CenterMiddle,
        Grid::parse("KYP VWW RWB")
    )]
    #[case::center_middle_has_tie(
        Grid::parse("KYP YGW RWB"),
        Position::CenterMiddle,
        Grid::parse("KYP YGW RWB")
    )]
    #[case::center_right_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::CenterRight,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::center_right_has_majority(
        Grid::parse("KYB VGW ROB"),
        Position::CenterRight,
        Grid::parse("KYB VGB ROB")
    )]
    #[case::bottom_left_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::BottomLeft,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::bottom_left_has_majority(
        Grid::parse("KYP OGW ROB"),
        Position::BottomLeft,
        Grid::parse("KYP OGW OOB")
    )]
    #[case::bottom_middle_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::BottomMiddle,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::bottom_middle_has_majority(
        Grid::parse("KYP VGW BOB"),
        Position::BottomMiddle,
        Grid::parse("KYP VGW BBB")
    )]
    #[case::bottom_right_no_majority(
        Grid::parse("KYP VGW ROB"),
        Position::BottomRight,
        Grid::parse("KYP VGW ROB")
    )]
    #[case::bottom_right_has_majority(
        Grid::parse("KYP VGW RWB"),
        Position::BottomRight,
        Grid::parse("KYP VGW RWW")
    )]
    fn recolor_to_neighbors(#[case] mut grid: Grid, #[case] pos: Position, #[case] expected: Grid) {
        grid.recolor_to_neighbors(pos as usize);
        assert_eq!(expected, grid);
    }
}
