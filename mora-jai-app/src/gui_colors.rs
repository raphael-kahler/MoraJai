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
        Color::Gray => iced::Color::from_rgb8(153, 153, 153),
        Color::Black => iced::Color::from_rgb8(0, 0, 0),
        Color::Green => iced::Color::from_rgb8(15, 128, 18),
        Color::Pink => iced::Color::from_rgb8(242, 157, 174),
        Color::Yellow => iced::Color::from_rgb8(255, 255, 51),
        Color::Violet => iced::Color::from_rgb8(128, 0, 125),
        Color::White => iced::Color::from_rgb8(255, 255, 255),
        Color::Red => iced::Color::from_rgb8(252, 0, 23),
        Color::Orange => iced::Color::from_rgb8(252, 163, 38),
        Color::Blue => iced::Color::from_rgb8(5, 20, 250),
    }
}
