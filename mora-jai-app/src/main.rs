use iced::border::Radius;
use iced::widget::{Image, button, column, container, row, text};
use iced::{Alignment, Element, Shadow, Vector};
use mora_jai::{mechanics::*, solver};

#[derive(Default, Debug, Clone)]
struct State {
    mode: Mode,
    selected_color: Color,
    grid: Grid,
    corners: Corners,
    solution: Vec<Position>,
    box_to_solve: MoraJaiBox,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
enum Mode {
    #[default]
    Edit,
    Play,
}

#[derive(Debug, Clone)]
enum Message {
    ChooseColor(Color),
    PressButton(Position),
    PressCorner(CornerPosition),
    SwitchMode(Mode),
    ResetBox,
}

fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .window_size(iced::Size::new(1000.0, 1000.0))
        .run()
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::ChooseColor(color) => {
            state.selected_color = color;
        }
        Message::PressButton(position) => match state.mode {
            Mode::Play => state.grid = state.grid.press_tile(position),
            Mode::Edit => {
                state.grid[position] = state.selected_color;
                compute_solution(state);
            },
        },
        Message::PressCorner(position) => match state.mode {
            Mode::Play => {
                if state.corners[position] != state.grid[position.to_grid_position()] {
                    reset_grid(state);
                }
            }
            Mode::Edit => {
                state.corners[position] = state.selected_color;
                compute_solution(state);
            },
        },
        Message::SwitchMode(mode) => {
            if mode == Mode::Play {
                state.box_to_solve = MoraJaiBox {
                    grid: state.grid.clone(),
                    corners: state.corners.clone(),
                }
            }
            state.mode = mode;
        }
        Message::ResetBox => {
            if state.mode == Mode::Play {
                reset_grid(state);
            }
        }
    }
}

fn compute_solution(state: &mut State) {
    let box_to_solve = MoraJaiBox {
        grid: state.grid.clone(),
        corners: state.corners.clone(),
    };
    state.solution = solver::solve_grid(&box_to_solve);
}

fn reset_grid(state: &mut State) {
    state.grid = state.box_to_solve.grid.clone();
}

fn view(state: &State) -> Element<'_, Message> {
    let color_buttons = container(row(Color::all_colors().map(|color| {
        button(text(color.get_display_char()).size(30).center())
            .on_press(Message::ChooseColor(color))
            .width(60)
            .height(60)
            .style(move |_, _| button::Style::default().with_background(display_color(color)))
            .into()
    })));

    let play_button = button(text("Play")).on_press(Message::SwitchMode(Mode::Play));
    let edit_button = button(text("Edit")).on_press(Message::SwitchMode(Mode::Edit));
    let reset_button = button(text("Reset")).on_press(Message::ResetBox);
    let solution = text(format!("Solution: {:?}", state.solution));

    container(column![
        render_box(state),
        color_buttons,
        row![
            play_button,
            edit_button,
            reset_button,
        ],
        solution,
    ])
    .into()
}

fn render_box(state: &State) -> iced::widget::Container<'_, Message> {
    container(
        column![
            row![
                to_corner_button(&state.corners, CornerPosition::TopLeft),
                iced::widget::space::horizontal(),
                to_corner_button(&state.corners, CornerPosition::TopRight),
            ],
            row![render_grid(&state.grid)],
            row![
                to_corner_button(&state.corners, CornerPosition::BottomLeft),
                iced::widget::space::horizontal(),
                to_corner_button(&state.corners, CornerPosition::BottomRight),
            ],
        ]
        .align_x(Alignment::Center),
    )
    .width(800)
    .height(800)
}

fn render_grid(grid: &Grid) -> iced::widget::Container<'_, Message> {
    let button_spacing = 20;
    container(
        column![
            row![
                to_grid_button(grid, Position::TopLeft),
                to_grid_button(grid, Position::TopMiddle),
                to_grid_button(grid, Position::TopRight),
            ]
            .spacing(button_spacing),
            row![
                to_grid_button(grid, Position::CenterLeft),
                to_grid_button(grid, Position::CenterMiddle),
                to_grid_button(grid, Position::CenterRight),
            ]
            .spacing(button_spacing),
            row![
                to_grid_button(grid, Position::BottomLeft),
                to_grid_button(grid, Position::BottomMiddle),
                to_grid_button(grid, Position::BottomRight),
            ]
            .spacing(button_spacing),
        ]
        .spacing(button_spacing),
    )
    .padding(75)
    .style(|_| container::Style {
        border: iced::Border {
            color: iced::Color::from_rgb(0.32, 0.21, 0.13),
            width: 7.0,
            radius: Radius::new(35),
        },
        ..Default::default()
    })
}

fn to_corner_button<'a>(corners: &Corners, position: CornerPosition) -> button::Button<'a, Message> {
    to_button(
        100,
        display_color(corners[position]),
        Message::PressCorner(position),
    )
}

fn to_grid_button(grid: &Grid, position: Position) -> button::Button<'_, Message> {
    let color = display_color(grid[position]);
    to_button(150, color, Message::PressButton(position))
}

fn to_button<'a>(size: u32, color: iced::Color, message: Message) -> button::Button<'a, Message> {
    let button_size = size;
    let radius = 20;

    let image = Image::new("assets/glass-100.jpg")
        .content_fit(iced::ContentFit::Cover)
        .border_radius(radius)
        .opacity(0.3);

    // button(text(color.get_display_char()).size(40).center())
    button(image)
        .on_press(message)
        .width(button_size)
        .height(button_size)
        .padding(0)
        .style(move |_, _| button::Style {
            background: Some(iced::Background::Color(color)),
            border: iced::Border {
                color,
                width: 00.0,
                radius: Radius::new(radius),
            },
            shadow: Shadow {
                color,
                offset: Vector::default(),
                blur_radius: 11.0,
            },
            snap: false,
            text_color: iced::Color::default(),
        })
}

fn display_color(color: Color) -> iced::Color {
    match color {
        Color::Gray => iced::Color::from_rgb(0.7, 0.7, 0.7),
        Color::Black => iced::Color::from_rgb(0.0, 0.0, 0.0),
        Color::Green => iced::Color::from_rgb(0.06, 0.5, 0.07),
        Color::Pink => iced::Color::from_rgb(1.0, 0.75, 0.8),
        Color::Yellow => iced::Color::from_rgb(1.0, 1.0, 0.2),
        Color::Violet => iced::Color::from_rgb(0.5, 0.0, 0.49),
        Color::White => iced::Color::from_rgb(1.0, 1.0, 1.0),
        Color::Red => iced::Color::from_rgb(0.99, 0.0, 0.09),
        Color::Orange => iced::Color::from_rgb(0.99, 0.64, 0.15),
        Color::Blue => iced::Color::from_rgb(0.02, 0.08, 0.98),
    }
}
