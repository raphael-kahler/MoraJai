use mora_jai::mechanics::Color;

/// The background color of the outer part of the box.
pub fn box_surface_outer() -> iced::Background {
    iced::Background::Gradient(iced::Gradient::Linear(
        iced::gradient::Linear::new(0)
            .add_stop(0.0, iced::Color::from_rgb8(73, 50, 36))
            .add_stop(1.0, iced::Color::from_rgb8(84, 57, 40)),
    ))
}

/// The background color of the inner part of the box.
pub fn box_surface_inner() -> iced::Background {
    iced::Background::Gradient(iced::Gradient::Linear(
        iced::gradient::Linear::new(0)
            .add_stop(0.0, iced::Color::from_rgb8(52, 44, 37))
            .add_stop(1.0, iced::Color::from_rgb8(66, 55, 44)),
    ))
}

/// The border color of the box.
pub fn box_border() -> iced::Color {
    iced::Color::from_rgb8(125, 83, 41)
}

/// The color of a pressable Mora Jai button.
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
