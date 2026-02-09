use iced::border::Radius;
use iced::widget::{Image, button, column, container, pick_list, row, text};
use iced::{Alignment, Element, Shadow, Vector};
use mora_jai::presets::BoxPreset;
use mora_jai::{mechanics::*, solver};

/// The application state.
#[derive(Default, Debug, Clone)]
struct State {
    mode: Mode,
    selected_color: Color,
    grid: Grid,
    corners: Corners,
    solution: Vec<Position>,
    box_to_solve: MoraJaiBox,
    selected_preset: Option<BoxPreset>,
}

/// Whether the Mora Jai box is in edit or play mode.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
enum Mode {
    #[default]
    Edit,
    Play,
}

/// The possible user interactions.
#[derive(Debug, Clone)]
enum Message {
    ChooseColor(Color),
    PressButton(Position),
    PressCorner(CornerPosition),
    SwitchMode(Mode),
    ResetBox,
    SelectPreset(BoxPreset),
}

fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .window_size(iced::Size::new(1000.0, 1000.0))
        .run()
}

/// Update the application state.
fn update(state: &mut State, message: Message) {
    match message {
        Message::ChooseColor(color) => {
            state.selected_color = color;
        }
        Message::PressButton(position) => match state.mode {
            Mode::Play => state.grid = state.grid.press_tile(position),
            Mode::Edit => {
                state.grid[position] = state.selected_color;
                // compute_solution(state);
            }
        },
        Message::PressCorner(position) => match state.mode {
            Mode::Play => {
                if state.corners[position] != state.grid[position.to_grid_position()] {
                    reset_grid(state);
                }
            }
            Mode::Edit => {
                state.corners[position] = state.selected_color;
                // compute_solution(state);
            }
        },
        Message::SwitchMode(mode) => {
            match mode {
                Mode::Play => {
                    state.box_to_solve = MoraJaiBox {
                        grid: state.grid.clone(),
                        corners: state.corners.clone(),
                    };
                    compute_solution(state);
                }
                Mode::Edit => reset_grid(state),
            };
            state.mode = mode;
        }
        Message::ResetBox => {
            if state.mode == Mode::Play {
                reset_grid(state);
            }
        }
        Message::SelectPreset(preset) => {
            state.box_to_solve = preset.initial_box.clone();
            state.grid = preset.initial_box.grid.clone();
            state.corners = preset.initial_box.corners.clone();
            state.selected_preset = Some(preset);
            if state.mode == Mode::Play {
                compute_solution(state);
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

/// Render the application based on the current state.
fn view(state: &State) -> Element<'_, Message> {
    container(
        column![
            render_box(state),
            render_game_buttons(state),
            match state.mode {
                Mode::Edit => render_color_select_buttons(state),
                Mode::Play => render_solution(state),
            },
            render_preset_selection(state),
        ]
        .spacing(10),
    )
    .into()
}

fn render_box(state: &State) -> iced::widget::Container<'_, Message> {
    container(
        column![
            row![
                corner_button(&state.corners, CornerPosition::TopLeft),
                iced::widget::space::horizontal(),
                corner_button(&state.corners, CornerPosition::TopRight),
            ],
            row![render_grid(&state.grid)],
            row![
                corner_button(&state.corners, CornerPosition::BottomLeft),
                iced::widget::space::horizontal(),
                corner_button(&state.corners, CornerPosition::BottomRight),
            ],
        ]
        .align_x(Alignment::Center),
    )
    .width(640)
    .height(640)
    .padding(30)
    .style(|_| container::Style {
        background: Some(gui_colors::box_surface_outer()),
        border: iced::Border {
            color: gui_colors::box_border(),
            width: 7.0,
            radius: Radius::new(35),
        },
        ..Default::default()
    })
}

fn render_grid(grid: &Grid) -> iced::widget::Container<'_, Message> {
    let button_spacing = 20;
    container(
        column![
            row![
                grid_button(grid, Position::TopLeft),
                grid_button(grid, Position::TopMiddle),
                grid_button(grid, Position::TopRight),
            ]
            .spacing(button_spacing),
            row![
                grid_button(grid, Position::CenterLeft),
                grid_button(grid, Position::CenterMiddle),
                grid_button(grid, Position::CenterRight),
            ]
            .spacing(button_spacing),
            row![
                grid_button(grid, Position::BottomLeft),
                grid_button(grid, Position::BottomMiddle),
                grid_button(grid, Position::BottomRight),
            ]
            .spacing(button_spacing),
        ]
        .spacing(button_spacing),
    )
    .padding(45)
    .style(|_| container::Style {
        background: Some(gui_colors::box_surface_inner()),
        border: iced::Border {
            color: gui_colors::box_border(),
            width: 7.0,
            radius: Radius::new(35),
        },
        ..Default::default()
    })
}

fn corner_button<'a>(corners: &Corners, position: CornerPosition) -> button::Button<'a, Message> {
    let color = gui_colors::button(corners[position]);
    render_box_button(75, color, Message::PressCorner(position))
}

fn grid_button(grid: &Grid, position: Position) -> button::Button<'_, Message> {
    let color = gui_colors::button(grid[position]);
    render_box_button(100, color, Message::PressButton(position))
}

fn render_box_button<'a>(
    size: u32,
    color: iced::Color,
    message: Message,
) -> button::Button<'a, Message> {
    let button_size = size;
    let radius = 20;

    let image = Image::new("assets/glass-100.jpg")
        .content_fit(iced::ContentFit::Cover)
        .border_radius(radius)
        .opacity(0.3);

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
                blur_radius: 7.0,
            },
            snap: false,
            text_color: iced::Color::default(),
        })
}

fn render_color_select_buttons<'a>(state: &'a State) -> container::Container<'a, Message> {
    container(
        row(Color::all_colors().map(|color| {
            button(text(color.get_display_char()).size(30).center())
                .on_press(Message::ChooseColor(color))
                .width(60)
                .height(60)
                .style(move |_, _| button::Style {
                    background: Some(iced::Background::Color(gui_colors::button(color))),
                    border: if state.selected_color == color {
                        iced::Border {
                            color: iced::Color::from_rgb(0.2, 0.2, 0.2),
                            width: 3.0,
                            ..Default::default()
                        }
                    } else {
                        iced::Border::default()
                    },
                    ..Default::default()
                })
                .into()
        }))
        .spacing(5),
    )
}

fn render_game_buttons<'a>(state: &'a State) -> row::Row<'a, Message> {
    let play_button = button(text("Play")).on_press(Message::SwitchMode(Mode::Play));
    let edit_button = button(text("Edit")).on_press(Message::SwitchMode(Mode::Edit));
    let reset_button = button(text("Reset")).on_press(Message::ResetBox);

    match state.mode {
        Mode::Edit => row![play_button],
        Mode::Play => row![edit_button, reset_button],
    }
}

fn render_solution<'a>(state: &'a State) -> container::Container<'a, Message> {
    let solution = text(format!("Solution: {:?}", state.solution));
    container(solution)
}

fn render_preset_selection<'a>(state: &'a State) -> container::Container<'a, Message> {
    container(pick_list(
        mora_jai::presets::presets(),
        state.selected_preset.clone(),
        Message::SelectPreset,
    ))
}

mod gui_colors {
    use mora_jai::mechanics::Color;

    pub fn box_surface_outer() -> iced::Background {
        iced::Background::Gradient(iced::Gradient::Linear(
            iced::gradient::Linear::new(0)
                .add_stop(0.0, iced::Color::from_rgb8(73, 50, 36))
                .add_stop(1.0, iced::Color::from_rgb8(84, 57, 40)),
        ))
    }

    pub fn box_surface_inner() -> iced::Background {
        iced::Background::Gradient(iced::Gradient::Linear(
            iced::gradient::Linear::new(0)
                .add_stop(0.0, iced::Color::from_rgb8(52, 44, 37))
                .add_stop(1.0, iced::Color::from_rgb8(66, 55, 44)),
        ))
    }

    pub fn box_border() -> iced::Color {
        iced::Color::from_rgb8(125, 83, 41)
    }

    pub fn button(color: Color) -> iced::Color {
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
}
