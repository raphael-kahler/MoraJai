use iced::Element;
use iced::widget::{button, column, container, row, text};
use mora_jai::mechanics::*;

#[derive(Default, Debug, Clone)]
struct State {
    mode: Mode,
    selected_color: Color,
    buttons: Grid,
    corners: Corners,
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
    SwitchMode(Mode),
    ResetBox,
}

fn main() -> iced::Result {
    iced::run(update, view)
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::ChooseColor(color) => {
            state.selected_color = color;
        }
        Message::PressButton(position) => match state.mode {
            Mode::Play => state.buttons = state.buttons.press_tile(position),
            Mode::Edit => state.buttons[position] = state.selected_color,
        },
        Message::SwitchMode(mode) => {
            if mode == Mode::Play {
                state.box_to_solve = MoraJaiBox {
                    grid: state.buttons.clone(),
                    corners: state.corners.clone(),
                }
            }
            state.mode = mode;
        }
        Message::ResetBox => {
            if state.mode == Mode::Play  {
                state.buttons = state.box_to_solve.grid.clone();
            }
        }
    }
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

    container(column![
        render_grid(&state.buttons),
        color_buttons,
        play_button,
        edit_button,
        reset_button
    ])
    .into()
}

fn render_grid(grid: &Grid) -> iced::widget::Container<'_, Message> {
    container(column![
        row![
            to_button(grid, Position::TopLeft),
            to_button(grid, Position::TopMiddle),
            to_button(grid, Position::TopRight),
        ],
        row![
            to_button(grid, Position::CenterLeft),
            to_button(grid, Position::CenterMiddle),
            to_button(grid, Position::CenterRight),
        ],
        row![
            to_button(grid, Position::BottomLeft),
            to_button(grid, Position::BottomMiddle),
            to_button(grid, Position::BottomRight),
        ],
    ])
}

fn to_button(grid: &Grid, position: Position) -> button::Button<'_, Message> {
    let color = grid[position];
    button(text(color.get_display_char()).size(40).center())
        .on_press(Message::PressButton(position))
        .width(80)
        .height(80)
        .style(move |_, _| button::Style::default().with_background(display_color(color)))
}

fn display_color(color: Color) -> iced::Color {
    match color {
        Color::Gray => iced::Color::from_rgb(0.83, 0.83, 0.83),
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
