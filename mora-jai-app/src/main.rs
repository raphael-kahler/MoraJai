mod gui_colors;
mod styles;

use iced::widget::{Image, button, column, container, pick_list, row, text};
use iced::{Alignment, Element};
use mora_jai::presets::BoxPreset;
use mora_jai::{mechanics::*, solver};

/// The application state.
#[derive(Default, Debug, Clone)]
struct State {
    /// The current game mode of the Mora Jai box.
    mode: Mode,
    /// The selected color when in edit mode.
    selected_color: Color,
    /// The inner grid buttons of the box.
    grid: Grid,
    /// The corner buttons of the box.
    corners: Corners,
    /// The solution to the box. First option is whether the solution was computed, the second option is whether a solution exists.
    solution: Option<Option<Vec<Position>>>,
    /// The box that should be solved. Used for resetting back to the original state of the box.
    box_to_solve: MoraJaiBox,
    /// The selected preset, if any.
    selected_preset: Option<BoxPreset>,
}

/// Whether the Mora Jai box is in edit or play mode.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
enum Mode {
    #[default]
    Edit,
    Play,
    Solved,
}

/// The possible user interactions.
#[derive(Debug, Clone)]
enum Message {
    ChooseColor(Color),
    PressButton(Position),
    PressCorner(CornerPosition),
    SwitchMode(Mode),
    ResetBox,
    ComputeSolution,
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
            Mode::Play => {
                state.grid = state.grid.press_tile(position);
                if state.grid.is_solution(&state.corners) {
                    state.mode = Mode::Solved;
                }
            }
            Mode::Edit => {
                state.grid[position] = state.selected_color;
            }
            Mode::Solved => {}
        },
        Message::PressCorner(position) => match state.mode {
            Mode::Play => {
                if state.corners[position] != state.grid[position.to_grid_position()] {
                    reset_grid(state);
                }
            }
            Mode::Edit => {
                state.corners[position] = state.selected_color;
            }
            Mode::Solved => {}
        },
        Message::SwitchMode(mode) => {
            switch_to_mode(state, mode);
        }
        Message::ResetBox => {
            reset_grid(state);
        }
        Message::ComputeSolution => compute_solution(state),
        Message::SelectPreset(preset) => {
            state.grid = preset.initial_box.grid.clone();
            state.corners = preset.initial_box.corners.clone();
            state.selected_preset = Some(preset);
            switch_to_mode(state, Mode::Play);
        }
    }
}

fn switch_to_mode(state: &mut State, mode: Mode) {
    match mode {
        Mode::Play => {
            state.box_to_solve = MoraJaiBox {
                grid: state.grid.clone(),
                corners: state.corners.clone(),
            };
        }
        Mode::Edit => {
            state.grid = state.box_to_solve.grid.clone();
        }
        Mode::Solved => {}
    };
    state.mode = mode;
    state.solution = None;
}

fn compute_solution(state: &mut State) {
    let box_to_solve = MoraJaiBox {
        grid: state.grid.clone(),
        corners: state.corners.clone(),
    };
    state.solution = Some(solver::solve_grid(&box_to_solve));
}

fn reset_grid(state: &mut State) {
    state.grid = state.box_to_solve.grid.clone();
}

/// Render the application based on the current state.
fn view(state: &State) -> Element<'_, Message> {
    let mut items =
        column![render_menus(state), render_title(state), render_box(state),].spacing(10);

    if state.mode == Mode::Edit {
        items = items.push(render_color_select_buttons(state));
    }

    if let Some(solution) = &state.solution {
        items = items.push(render_solution(solution));
    }

    items.into()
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
    .style(|_| styles::mora_jai_box())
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
    .style(|_| styles::button_grid())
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
        .style(move |_, _| styles::box_button(color, radius))
}

fn render_color_select_buttons<'a>(state: &'a State) -> container::Container<'a, Message> {
    container(
        row(Color::all_colors().map(|color| {
            button(text(color.get_display_char()).size(30).center())
                .on_press(Message::ChooseColor(color))
                .width(60)
                .height(60)
                .style(move |_, _| styles::color_select_button(state, color))
                .into()
        }))
        .spacing(5),
    )
}

fn render_menus<'a>(state: &'a State) -> row::Row<'a, Message> {
    let mut play_button = button(text("Play"));
    if state.mode != Mode::Play {
        play_button = play_button.on_press(Message::SwitchMode(Mode::Play));
    }

    let mut edit_button = button(text("Edit"));
    if state.mode != Mode::Edit {
        edit_button = edit_button.on_press(Message::SwitchMode(Mode::Edit));
    }

    let reset_button = button(text("Reset")).on_press(Message::ResetBox);
    let solve_button = button(text("Solve")).on_press(Message::ComputeSolution);

    row![
        play_button,
        reset_button,
        edit_button,
        solve_button,
        render_preset_selection(state),
    ]
}

fn render_title<'a>(state: &'a State) -> container::Container<'a, Message> {
    let title = match state.mode {
        Mode::Edit => "Editing",
        Mode::Play => "Playing",
        Mode::Solved => "Solved",
    };

    container(text(title).size(20))
}

fn render_solution<'a>(solution: &'a Option<Vec<Position>>) -> container::Container<'a, Message> {
    let solution_text = match solution {
        None => text("No solution found"),
        Some(moves) => text(format!(
            "Solution: {}",
            Vec::from_iter(moves.iter().map(|p| p.to_string())).join(", ")
        )),
    };

    container(solution_text)
}

fn render_preset_selection<'a>(state: &'a State) -> container::Container<'a, Message> {
    container(
        pick_list(
            mora_jai::presets::presets(),
            state.selected_preset.clone(),
            Message::SelectPreset,
        )
        .placeholder("Select preset..."),
    )
}
