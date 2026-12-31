mod region;

pub use region::{EffectRegion, pixel_ranges};

use crate::{
    Error,
    annotation::{AnnotationDraft, InvalidAnnotation},
    tool::Tool,
};
use iced::Vector;
use std::num::NonZeroU32;
use tvert_image::CapturedImage;

/// An image operation retained in the editor's ordered history
#[derive(Debug)]
pub struct PixelEffect {
    region: EffectRegion,
    operation: Operation,
}

/// Sizes are measured in captured-image pixels
#[derive(Debug, Clone, Copy)]
enum Operation {
    Pixelate { block_size: NonZeroU32 },
    Blur { sigma: f32 },
}

impl PixelEffect {
    /// Returns the selected region in captured-image coordinates
    pub const fn region(&self) -> &EffectRegion {
        &self.region
    }

    /// Applies the effect to the image's current pixels.
    ///
    /// # Errors
    ///
    /// Returns an error if mapping the region or processing its pixels fails.
    pub fn apply(&self, image: &mut CapturedImage) -> Result<(), Error> {
        let (x, y) = self.region.pixel_ranges(image.size())?;
        match self.operation {
            Operation::Pixelate { block_size } => image.pixelate(x, y, block_size)?,
            Operation::Blur { sigma } => image.blur(x, y, sigma)?,
        }
        Ok(())
    }

    /// Returns a copy whose region is moved by `offset` captured-image pixels
    pub const fn translated(&self, offset: Vector) -> Self {
        Self {
            region: self.region.translated(offset),
            ..*self
        }
    }
}

impl TryFrom<&AnnotationDraft> for PixelEffect {
    type Error = InvalidAnnotation;

    fn try_from(draft: &AnnotationDraft) -> Result<Self, Self::Error> {
        let operation = match draft.tool {
            Tool::Pixelate => Operation::Pixelate {
                block_size: NonZeroU32::new(draft.size.into()).ok_or(InvalidAnnotation)?,
            },
            Tool::Blur => Operation::Blur {
                sigma: draft.size.into(),
            },
            _ => return Err(InvalidAnnotation),
        };
        Ok(Self {
            region: EffectRegion::try_from(draft)?,
            operation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use iced::{Color, Point};
    use tvert_image::PixelSize;

    #[test]
    fn includes_fractional_edge_pixels_and_clips_to_the_image() {
        let effect = assert_ok!(PixelEffect::try_from(&AnnotationDraft {
            tool: Tool::Pixelate,
            size: 16,
            stroke_color: Color::BLACK,
            points: vec![Point::new(5.0, 2.0), Point::new(1.8, 0.2)],
        }));
        let size = assert_ok!(PixelSize::try_from((4, 1)));
        let mut image = assert_ok!(CapturedImage::new(
            size,
            vec![0, 0, 0, 255, 30, 0, 0, 255, 60, 0, 0, 255, 90, 0, 0, 255],
        ));

        assert_ok!(effect.apply(&mut image));

        assert_eq!(
            image.rgba(),
            [0, 0, 0, 255, 60, 0, 0, 255, 60, 0, 0, 255, 60, 0, 0, 255]
        );
    }

    #[test]
    fn applies_the_block_size_retained_by_the_draft() {
        let effect = assert_ok!(PixelEffect::try_from(&AnnotationDraft {
            tool: Tool::Pixelate,
            size: 13,
            stroke_color: Color::BLACK,
            points: vec![Point::ORIGIN, Point::new(32.0, 1.0)],
        }));
        let size = assert_ok!(PixelSize::try_from((32, 1)));
        let rgba = (0..32).flat_map(|red| [red, 0, 0, 255]).collect();
        let mut image = assert_ok!(CapturedImage::new(size, rgba));

        assert_ok!(effect.apply(&mut image));

        let actual = image
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .step_by(8)
            .map(|&[red, _, _, _]| red)
            .collect::<Vec<_>>();
        assert_eq!(actual, [6, 6, 19, 19]);
    }
}
