/// A Mora Jai box. Consisting of nine pressable color buttons in a 3x3 grid, and four color indicators at the corners.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct MoraJaiBox {
    pub grid: Grid,
    pub corners: Corners,
}

impl MoraJaiBox {
    /// Parse a string of color characters into a Mora Jai box.
    ///
    /// The string is expected to have exactly 13 color characters (see [Color::parse]) with optional spaces.
    /// The ordering of the color characters is the 9 center buttons followed by the 4 corners, in the following order:
    ///
    /// ```text
    ///  9           10
    ///    ---------
    ///    | 0 1 2 |
    ///    | 3 4 5 |
    ///    | 6 7 8 |
    ///    ---------
    /// 11           12
    /// ```
    pub fn parse(string: &str) -> Self {
        let mut buttons = [Color::Gray; 9];
        let mut corners = [Color::Gray; 4];
        let mut idx = 0;

        for c in string.chars() {
            if c == ' ' {
                continue;
            }

            if idx < 9 {
                buttons[idx] = Color::parse(c);
            } else if idx < 13 {
                corners[idx - 9] = Color::parse(c);
            } else {
                panic!("More than 13 entries in Mora Jai box string {string}");
            }

            idx += 1;
        }

        if idx < 13 {
            panic!("Fewer than 13 entries in Mora Jai box string {string}");
        }

        MoraJaiBox {
            grid: Grid { buttons },
            corners: Corners::new(corners),
        }
    }
}

/// The position of a corner color on the box.
#[derive(Copy, Clone, Debug)]
pub enum CornerPosition {
    TopLeft = 0,
    TopRight = 1,
    BottomLeft = 2,
    BottomRight = 3,
}

impl CornerPosition {
    pub fn to_grid_position(&self) -> Position {
        match self {
            CornerPosition::TopLeft => Position::TopLeft,
            CornerPosition::TopRight => Position::TopRight,
            CornerPosition::BottomLeft => Position::BottomLeft,
            CornerPosition::BottomRight => Position::BottomRight,
        }
    }
}

/// The position of a button on the grid.
#[derive(Copy, Clone, Debug, PartialEq)]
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

impl Position {
    fn to_index(self) -> usize {
        self as usize
    }

    pub fn from_index(idx: usize) -> Self {
        match idx {
            0 => Self::TopLeft,
            1 => Self::TopMiddle,
            2 => Self::TopRight,
            3 => Self::CenterLeft,
            4 => Self::CenterMiddle,
            5 => Self::CenterRight,
            6 => Self::BottomLeft,
            7 => Self::BottomMiddle,
            8 => Self::BottomRight,
            _ => panic!("Invalid position index {idx}."),
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TopLeft => write!(f, "Top Left"),
            Self::TopMiddle => write!(f, "Top Middle"),
            Self::TopRight => write!(f, "Top Right"),
            Self::CenterLeft => write!(f, "Center Left"),
            Self::CenterMiddle => write!(f, "Center Middle"),
            Self::CenterRight => write!(f, "Center Right"),
            Self::BottomLeft => write!(f, "Bottom Left"),
            Self::BottomMiddle => write!(f, "Bottom Middle"),
            Self::BottomRight => write!(f, "Bottom Right"),
        }
    }
}

/// The corner colors on a Mora Jai box.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Corners {
    pub top_left: Color,
    pub top_right: Color,
    pub bottom_left: Color,
    pub bottom_right: Color,
}

impl Corners {
    fn new(corners: [Color; 4]) -> Self {
        Self {
            top_left: corners[0],
            top_right: corners[1],
            bottom_left: corners[2],
            bottom_right: corners[3],
        }
    }

    /// Check if all four corner colors are set.
    ///
    /// Returns false if any corner is set to gray.
    pub fn is_fully_set(&self) -> bool {
        self.top_left != Color::Gray
            && self.top_right != Color::Gray
            && self.bottom_left != Color::Gray
            && self.bottom_right != Color::Gray
    }
}

impl std::ops::Index<CornerPosition> for Corners {
    type Output = Color;

    fn index(&self, position: CornerPosition) -> &Self::Output {
        match position {
            CornerPosition::TopLeft => &self.top_left,
            CornerPosition::TopRight => &self.top_right,
            CornerPosition::BottomLeft => &self.bottom_left,
            CornerPosition::BottomRight => &self.bottom_right,
        }
    }
}

impl std::ops::IndexMut<CornerPosition> for Corners {
    fn index_mut(&mut self, position: CornerPosition) -> &mut Self::Output {
        match position {
            CornerPosition::TopLeft => &mut self.top_left,
            CornerPosition::TopRight => &mut self.top_right,
            CornerPosition::BottomLeft => &mut self.bottom_left,
            CornerPosition::BottomRight => &mut self.bottom_right,
        }
    }
}

/// The color of a Mora Jai button.
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    /// No effect.
    #[default]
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
    /// Color  | Character
    /// ------ | ---------
    /// Gray   | .
    /// Black  | K
    /// Green  | G
    /// Pink   | P
    /// Yellow | Y
    /// Violet | V
    /// White  | W
    /// Red    | R
    /// Orange | O
    /// Blue   | B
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

    /// Get an array of all colors.
    pub fn all_colors() -> [Color; 10] {
        [
            Color::Gray,
            Color::Black,
            Color::Green,
            Color::Pink,
            Color::Yellow,
            Color::Violet,
            Color::White,
            Color::Red,
            Color::Orange,
            Color::Blue,
        ]
    }
}


#[derive(Default, Debug, PartialEq, Eq, Hash, Clone)]
pub struct Grid {
    buttons: [Color; 9],
}

impl std::ops::Index<Position> for Grid {
    type Output = Color;

    fn index(&self, index: Position) -> &Self::Output {
        &self.buttons[index as usize]
    }
}

impl std::ops::IndexMut<Position> for Grid {
    fn index_mut(&mut self, index: Position) -> &mut Self::Output {
        &mut self.buttons[index as usize]
    }
}

impl Grid {
    /// Check if the current grid state is a solution for the Mora Jai box.
    pub fn is_solution(&self, corners: &Corners) -> bool {
        self[Position::TopLeft] == corners[CornerPosition::TopLeft]
            && self[Position::TopRight] == corners[CornerPosition::TopRight]
            && self[Position::BottomLeft] == corners[CornerPosition::BottomLeft]
            && self[Position::BottomRight] == corners[CornerPosition::BottomRight]
    }

    /// Press a button on the Mora Jai box and return the resulting grid state.
    pub fn press_tile(&self, pos: Position) -> Grid {
        let tile_color = self[pos];
        let mut effect_color = tile_color;
        if effect_color == Color::Blue {
            effect_color = self[Position::CenterMiddle];
        }

        let mut copy = self.copy();
        copy.apply_color_effect(pos.to_index(), effect_color, tile_color);
        copy
    }

    /// Apply the effect of the specified color to the specified button position on the grid.
    ///
    /// Specifies the effect color explicitly because blue buttons can use the effects of other colors,
    /// so the position itself is not enough information.
    fn apply_color_effect(&mut self, idx: usize, effect_color: Color, tile_color: Color) {
        match effect_color {
            Color::Black => self.rotate_row_right(idx / 3),
            Color::Green => self.mirror_tile(idx),
            Color::Pink => self.rotate_around(idx),
            Color::Yellow => self.move_tile_up(idx),
            Color::Violet => self.move_tile_down(idx),
            Color::White => self.color_grays(idx, tile_color),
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

    /// Determine if two positions are neighbors.
    ///
    /// Neighbors are horizontally or vertically connecting positions.
    fn are_neighbors(a: usize, b: usize) -> bool {
        (a == b + 3) || (a + 3 == b) || (a % 3 != 2 && a + 1 == b) || (b % 3 != 2 && a == b + 1)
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
    #[cfg(test)]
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

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;

    #[rstest]
    #[case(0, 1, true)]
    #[case(0, 2, false)]
    #[case(0, 3, true)]
    #[case(0, 4, false)]
    #[case(5, 2, true)]
    #[case(5, 4, true)]
    #[case(5, 6, false)]
    #[case(5, 8, true)]
    fn are_neighbors(#[case] a: usize, #[case] b: usize, #[case] expected: bool) {
        assert_eq!(expected, Grid::are_neighbors(a, b));
    }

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
    #[case::center_right_no_majority_2(
        Grid::parse("GP. .OO B.B"),
        Position::CenterRight,
        Grid::parse("GP. .OO B.B")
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

    #[rstest]
    #[case::blue_using_white_power(
        Grid::parse("... BW. ..."),
        Position::CenterLeft,
        Grid::parse("B.. .W. B..")
    )]
    fn grid_tests(#[case] grid: Grid, #[case] pos: Position, #[case] expected: Grid) {
        let result = grid.press_tile(pos);
        assert_eq!(expected, result);
    }
}
