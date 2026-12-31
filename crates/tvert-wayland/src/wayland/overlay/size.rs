use crate::{Error, LogicalRect};
use std::{fmt::Display, num::NonZeroI32};

/// Positive surface dimensions representable as viewport destinations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceSize {
    width: NonZeroI32,
    height: NonZeroI32,
}

impl SurfaceSize {
    /// Returns a desktop area of this size at the origin.
    ///
    /// Stands in for a missing output placement, making desktop and surface
    /// coordinates coincide. It cannot relate several outputs to each other.
    pub const fn at_origin(self) -> LogicalRect {
        LogicalRect {
            x: 0,
            y: 0,
            width: self.width.unsigned_abs(),
            height: self.height.unsigned_abs(),
        }
    }
    pub const fn width(self) -> i32 {
        self.width.get()
    }

    pub const fn height(self) -> i32 {
        self.height.get()
    }
}

impl TryFrom<(u32, u32)> for SurfaceSize {
    type Error = Error;

    fn try_from((width, height): (u32, u32)) -> Result<Self, Self::Error> {
        let unsupported = || Error::UnsupportedOverlaySize { width, height };

        let width = i32::try_from(width)
            .ok()
            .and_then(NonZeroI32::new)
            .ok_or_else(unsupported)?;
        let height = i32::try_from(height)
            .ok()
            .and_then(NonZeroI32::new)
            .ok_or_else(unsupported)?;

        Ok(Self { width, height })
    }
}

impl Display for SurfaceSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use rstest::rstest;
    use std::assert_matches;

    #[test]
    fn accepts_the_maximum_viewport_dimensions() {
        let size = assert_ok!(SurfaceSize::try_from((2_147_483_647, 2_147_483_647)));
        assert_eq!(size.width(), i32::MAX);
        assert_eq!(size.height(), i32::MAX);
    }

    #[rstest]
    #[case(0, 1)]
    #[case(1, 0)]
    #[case(2_147_483_648, 1)]
    #[case(1, 2_147_483_648)]
    fn rejects_unresolved_or_unpresentable_dimensions(#[case] width: u32, #[case] height: u32) {
        assert_matches!(
            assert_err!(SurfaceSize::try_from((width, height))),
            Error::UnsupportedOverlaySize { .. }
        );
    }
}
