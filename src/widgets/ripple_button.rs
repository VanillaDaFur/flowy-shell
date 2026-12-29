use iced::{
    Background, Color, Element, Event, Length, Padding, Rectangle, Shadow, Size,
    advanced::{
        Clipboard, Renderer, Shell, Widget,
        layout::{self, Layout},
        renderer,
        widget::{Tree, tree},
    },
    border, mouse,
    widget::container,
};

use crate::services::colors::Colors;

#[derive(Default, Copy, Clone)]
pub struct RippleButtonColors {
    pub background: Option<Color>,
    pub background_hovered: Option<Color>,
    pub background_toggled: Option<Color>,
    pub background_toggled_hovered: Option<Color>,
    pub foreground: Option<Color>,
    pub foreground_hovered: Option<Color>,
    pub foreground_toggled: Option<Color>,
    pub foreground_toggled_hovered: Option<Color>,
}

pub struct RippleButton<'a, Message> {
    content: Element<'a, Message>,
    toggled: bool,
    width: Length,
    height: Length,
    padding: Padding,
    on_press: Option<Message>,
    on_right_press: Option<Message>,
    on_middle_press: Option<Message>,
    on_release: Option<Message>,
    colors: Option<RippleButtonColors>,
    radius: Option<f32>,
    radius_toggled: Option<f32>,
    override_content_color: bool,
}

pub fn ripple_button<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>
) -> RippleButton<'a, Message> {
    RippleButton {
        content: container(content).center(Length::Fill).into(),
        toggled: false,
        width: Length::Fixed(80.0),
        height: Length::Fixed(50.0),
        padding: Padding::ZERO,
        on_press: None,
        on_right_press: None,
        on_middle_press: None,
        on_release: None,
        colors: None,
        radius: None,
        radius_toggled: None,
        override_content_color: true,
    }
}

#[derive(Default)]
struct State {
    is_pressed: bool,
    is_hovered: bool,
}

impl<'a, Message> RippleButton<'a, Message> {
    pub fn toggled(
        mut self,
        toggled: bool,
    ) -> Self {
        self.toggled = toggled;
        self
    }

    pub fn width(
        mut self,
        width: impl Into<Length>,
    ) -> Self {
        self.width = width.into();
        self
    }

    pub fn height(
        mut self,
        height: impl Into<Length>,
    ) -> Self {
        self.height = height.into();
        self
    }

    pub fn padding(
        mut self,
        padding: impl Into<Padding>,
    ) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn on_press(
        mut self,
        message: Message,
    ) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn on_right_press(
        mut self,
        message: Message,
    ) -> Self {
        self.on_right_press = Some(message);
        self
    }

    pub fn on_middle_press(
        mut self,
        message: Message,
    ) -> Self {
        self.on_middle_press = Some(message);
        self
    }

    pub fn on_release(
        mut self,
        message: Message,
    ) -> Self {
        self.on_release = Some(message);
        self
    }

    pub fn colors(
        mut self,
        colors: RippleButtonColors,
    ) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn radius(
        mut self,
        radius: f32,
    ) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn radius_toggled(
        mut self,
        radius: f32,
    ) -> Self {
        self.radius_toggled = Some(radius);
        self
    }

    pub fn override_content_color(
        mut self,
        override_color: bool,
    ) -> Self {
        self.override_content_color = override_color;
        self
    }

    fn resolve_colors(
        &self,
        hovered: bool,
    ) -> (Color, Color) {
        let default_colors = Colors::get();

        let (default_bg, default_fg) = match (self.toggled, hovered) {
            (false, false) => (
                default_colors.surface_container_low,
                default_colors.on_surface,
            ),
            (false, true) => (default_colors.surface_container, default_colors.tertiary),
            (true, false) => (default_colors.primary, default_colors.on_primary),
            (true, true) => (default_colors.primary_container, default_colors.on_primary),
        };

        let (custom_bg, custom_fg) = match &self.colors {
            Some(colors) => match (self.toggled, hovered) {
                (false, false) => (colors.background, colors.foreground),
                (false, true) => (colors.background_hovered, colors.foreground_hovered),
                (true, false) => (colors.background_toggled, colors.foreground_toggled),
                (true, true) => (
                    colors.background_toggled_hovered,
                    colors.foreground_toggled_hovered,
                ),
            },
            None => (None, None),
        };

        (
            custom_bg.unwrap_or_else(|| default_bg.into()),
            custom_fg.unwrap_or_else(|| default_fg.into()),
        )
    }
}

impl<'a, Message: Clone + 'a> Widget<Message, iced::Theme, iced::Renderer>
    for RippleButton<'a, Message>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(
        &self,
        tree: &mut Tree,
    ) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::padded(limits, self.width, self.height, self.padding, |limits| {
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits)
        })
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.children().next().unwrap(),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            return;
        }

        let state = tree.state.downcast_mut::<State>();
        let over = cursor.is_over(layout.bounds());

        if state.is_hovered != over {
            state.is_hovered = over;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(button)) if over => match button {
                mouse::Button::Left => {
                    state.is_pressed = true;
                    if let Some(message) = &self.on_press {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
                mouse::Button::Right => {
                    if let Some(message) = &self.on_right_press {
                        shell.publish(message.clone());
                        shell.capture_event();
                    }
                }
                mouse::Button::Middle => {
                    if let Some(message) = &self.on_middle_press {
                        shell.publish(message.clone());
                        shell.capture_event();
                    }
                }
                _ => {}
            },
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.is_pressed {
                    state.is_pressed = false;
                    if over {
                        if let Some(message) = &self.on_release {
                            shell.publish(message.clone());
                        }
                    }
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let (background, text_color) = self.resolve_colors(state.is_hovered);

        let content_style = if self.override_content_color {
            renderer::Style { text_color }
        } else {
            renderer::Style::default()
        };

        let height = layout.bounds().height;
        let radius = if self.toggled {
            self.radius_toggled.unwrap_or(height / 4.0)
        } else {
            self.radius.unwrap_or(height / 2.0)
        };

        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: border::rounded(radius),
                shadow: Shadow::default(),
                snap: false,
            },
            Background::Color(background),
        );

        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            &content_style,
            layout.children().next().unwrap(),
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> iced::advanced::mouse::Interaction {
        if cursor.is_over(layout.bounds()) && self.on_press.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, Message: Clone + 'a> From<RippleButton<'a, Message>> for Element<'a, Message> {
    fn from(button: RippleButton<'a, Message>) -> Self {
        Element::new(button)
    }
}
