use iced::{
    Color, Element, Font,
    alignment::{Horizontal, Vertical},
    widget::{Space, container, text},
};

use crate::services::colors::Colors;

pub struct StyledIcon {
    material: Option<String>,
    nerd: Option<String>,
    size: f32,
    color: Color,
}

pub fn styled_icon() -> StyledIcon {
    StyledIcon {
        material: None,
        nerd: None,
        size: 32.0,
        color: Colors::get().on_surface.into(),
    }
}

impl StyledIcon {
    pub fn material(
        mut self,
        icon: &str,
    ) -> Self {
        self.material = Some(icon.to_string());
        self
    }

    pub fn nerd(
        mut self,
        icon: &str,
    ) -> Self {
        self.nerd = Some(icon.to_string());
        self
    }

    pub fn size(
        mut self,
        size: f32,
    ) -> Self {
        self.size = size;
        self
    }

    pub fn color(
        mut self,
        color: impl Into<Color>,
    ) -> Self {
        self.color = color.into();
        self
    }
}

impl<'a, Message: 'a> From<StyledIcon> for Element<'a, Message> {
    fn from(icon: StyledIcon) -> Self {
        let glyph = icon
            .material
            .map(|name| (name, "Material Symbols Rounded"))
            .or(icon.nerd.map(|name| (name, "Symbols Nerd Font")));

        let content: Element<'a, Message> = match glyph {
            Some((glyph, family)) => text(glyph)
                .font(Font::with_name(family))
                .color(icon.color)
                .shaping(text::Shaping::Advanced)
                .size(icon.size)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .into(),
            None => Space::new().into(),
        };

        container(content)
            .width(icon.size)
            .height(icon.size)
            .into()
    }
}
