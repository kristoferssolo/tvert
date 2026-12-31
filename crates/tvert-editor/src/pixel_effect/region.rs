use crate::{
    Error,
    annotation::AnnotationDraft,
    guide, hit,
    viewport::{Viewport, rectangle_between, translate_rectangle},
};
use iced::{Color, Point, Rectangle, Size, Vector, widget::canvas::Frame};
use num_traits::ToPrimitive;
use std::ops::Range;
use tvert_image::PixelSize;

/// A retained selection shared by pixel effects
#[derive(Debug)]
pub struct EffectRegion {
    bounds: Rectangle,
}

impl EffectRegion {
    pub fn from_draft(draft: &AnnotationDraft) -> Option<Self> {
        rectangle_between(*draft.points.first()?, *draft.points.last()?)
            .map(|bounds| Self { bounds })
    }

    pub fn pixel_ranges(&self, size: PixelSize) -> Result<(Range<usize>, Range<usize>), Error> {
        pixel_ranges(self.bounds, size)
    }

    pub fn draw_selection(&self, frame: &mut Frame, viewport: Viewport) {
        guide::dashed(
            frame,
            self.canvas_bounds(viewport),
            Color::BLACK,
            Color::WHITE,
        );
    }

    /// Whether a canvas `point` falls within the region as displayed
    pub fn is_hit(&self, viewport: Viewport, point: Point) -> bool {
        hit::fill(self.canvas_bounds(viewport), point)
    }

    pub fn canvas_bounds(&self, viewport: Viewport) -> Rectangle {
        viewport.canvas_rectangle(self.bounds)
    }

    pub const fn translated(&self, offset: Vector) -> Self {
        Self {
            bounds: translate_rectangle(self.bounds, offset),
        }
    }

    /// Limits `offset` so the moved region stays within an image of `size`
    pub fn constrain_offset(&self, offset: Vector, size: Size) -> Vector {
        Vector::new(
            shift(offset.x, self.bounds.x, self.bounds.width, size.width),
            shift(offset.y, self.bounds.y, self.bounds.height, size.height),
        )
    }
}

/// Limits a one-axis `offset` to keep `start..start + length` within `0..extent`
fn shift(offset: f32, start: f32, length: f32, extent: f32) -> f32 {
    offset.min(extent - length - start).max(-start)
}

/// Covers `bounds`, in captured-image coordinates, with whole pixels of an
/// image of `size`, clipped to the image
pub fn pixel_ranges(
    bounds: Rectangle,
    size: PixelSize,
) -> Result<(Range<usize>, Range<usize>), Error> {
    let (width, height) = size.into();
    let left = pixel_edge(f64::from(bounds.x).floor(), width)?;
    let top = pixel_edge(f64::from(bounds.y).floor(), height)?;
    let right = pixel_edge(
        (f64::from(bounds.x) + f64::from(bounds.width)).ceil(),
        width,
    )?;
    let bottom = pixel_edge(
        (f64::from(bounds.y) + f64::from(bounds.height)).ceil(),
        height,
    )?;

    Ok((left..right, top..bottom))
}

fn pixel_edge(value: f64, extent: u32) -> Result<usize, Error> {
    value
        .clamp(0.0, f64::from(extent))
        .to_usize()
        .ok_or(Error::InvalidViewport)
}
