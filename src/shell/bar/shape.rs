use std::cell::Cell;

use iced::{
    Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme,
    advanced::{
        Clipboard, Shell, Widget,
        layout::{self, Layout},
        renderer,
        widget::{Operation, Tree},
    },
    mouse,
    widget::canvas::{self, Cache, Canvas, Geometry, Path},
};
use iced_exwlshell::{InputRegionActions, IntoRegionAction};

pub struct Shape {
    pub bar_height: f32,
    pub corner_size: f32,
    pub bottom: bool,
    pub color: Color,
}

#[derive(Default)]
pub struct ShapeState {
    cache: Cache,
    last_color: Cell<Option<Color>>,
}

impl<Message> canvas::Program<Message> for Shape {
    type State = ShapeState;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if state.last_color.get() != Some(self.color) {
            state.cache.clear();
            state.last_color.set(Some(self.color));
        }

        let geometry = state
            .cache
            .draw(renderer, bounds.size(), |frame| {
                let width = bounds.width;
                let height = bounds.height;
                let bar_height = self.bar_height;
                let corner_size = self.corner_size;
                let color = self.color;

                let point_from_edge = |x: f32, inset_y: f32| {
                    let y = if self.bottom {
                        height - inset_y
                    } else {
                        inset_y
                    };
                    Point::new(x, y)
                };

                let fillet = |edge_x, inset_x| {
                    Path::new(|builder| {
                        builder.move_to(point_from_edge(edge_x, bar_height));
                        builder.line_to(point_from_edge(inset_x, bar_height));
                        builder.arc_to(
                            point_from_edge(edge_x, bar_height),
                            point_from_edge(edge_x, bar_height + corner_size),
                            corner_size,
                        );
                        builder.close();
                    })
                };

                let top_left = point_from_edge(0.0, if self.bottom { bar_height } else { 0.0 });
                let body = Path::rectangle(top_left, Size::new(width, bar_height));

                let left = fillet(0.0, corner_size);
                let right = fillet(width, width - corner_size);

                frame.fill(&body, color);
                frame.fill(&left, color);
                frame.fill(&right, color);
            });

        vec![geometry]
    }
}

// The shape as a canvas, plus a declaration that only the bar body takes
// clicks; everything else on the surface passes through to apps below.
pub fn view<'a, Message: 'a>(shape: Shape) -> Element<'a, Message> {
    let (bar_height, bottom) = (shape.bar_height, shape.bottom);
    let canvas = Canvas::new(shape)
        .width(Length::Fill)
        .height(Length::Fill);

    Element::new(OnlyBody {
        content: canvas.into(),
        bar_height,
        bottom,
    })
}

struct OnlyBody<'a, Message> {
    content: Element<'a, Message>,
    bar_height: f32,
    bottom: bool,
}

impl<'a, Message> Widget<Message, Theme, Renderer> for OnlyBody<'a, Message> {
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
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let body = Rectangle {
            x: bounds.x,
            y: if self.bottom {
                bounds.y + bounds.height - self.bar_height
            } else {
                bounds.y
            },
            width: bounds.width,
            height: self.bar_height,
        };

        if let Ok(action) = body.to_add() {
            operation.custom(None, bounds, &mut InputRegionActions(vec![action]));
        }

        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
}
