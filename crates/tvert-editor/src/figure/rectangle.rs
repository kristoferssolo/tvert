use crate::{
    figure::Figure,
    viewport::{Viewport, translate_rectangle},
};
use iced::{Rectangle, Vector, widget::canvas::Path};

/// A rectangle in captured-image pixel coordinates
#[derive(Debug)]
pub struct RectangleFigure {
    bounds: Rectangle,
    filled: bool,
}

impl RectangleFigure {
    pub const fn new(bounds: Rectangle, filled: bool) -> Self {
        Self { bounds, filled }
    }
}

impl Figure for RectangleFigure {
    fn path(&self, viewport: Viewport) -> Path {
        let bounds = viewport.canvas_rectangle(self.bounds);
        Path::rectangle(bounds.position(), bounds.size())
    }

    fn translated(&self, offset: Vector) -> Box<dyn Figure> {
        Box::new(Self::new(
            translate_rectangle(self.bounds, offset),
            self.filled,
        ))
    }

    fn filled(&self) -> bool {
        self.filled
    }
}
