use iced::{
    Shadow, Vector,
    border::Radius,
    widget::{button, container},
};

use crate::{State, gui_colors};

/// The style of a pressable Mora Jai box button.
pub fn box_button(color: iced::Color, radius: u32) -> button::Style {
    button::Style {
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
    }
}

/// The style for the grid of the central nine Mora Jai buttons on the box.
pub fn button_grid() -> container::Style {
    container::Style {
        background: Some(gui_colors::box_surface_inner()),
        border: iced::Border {
            color: gui_colors::box_border(),
            width: 7.0,
            radius: Radius::new(35),
        },
        ..Default::default()
    }
}

/// The style of the Mora Jai box container.
pub fn mora_jai_box() -> container::Style {
    container::Style {
        background: Some(gui_colors::box_surface_outer()),
        border: iced::Border {
            color: gui_colors::box_border(),
            width: 7.0,
            radius: Radius::new(35),
        },
        ..Default::default()
    }
}

/// The style for the color selection buttons shown in edit mode.
pub fn color_select_button(state: &State, color: mora_jai::mechanics::Color) -> button::Style {
    button::Style {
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
    }
}
