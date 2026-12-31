use crate::{
    Error,
    wayland::shm::{ShmFormat, ShmRequirements},
};
use tvert_image::PixelSize;
use wayland_client::{WEnum, protocol::wl_shm::Format};

/// Validated layout for a supported four-byte-per-pixel SHM image.
///
/// Fields are private so dimensions and stride cannot be changed
/// independently after validation.
#[derive(Debug, Clone, Copy)]
pub struct ShmLayout {
    format: ShmFormat,
    size: PixelSize,
    stride: u32,
    pool_size: i32,
}

impl ShmLayout {
    /// Validates raw SHM requirements.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnsupportedShmFormat`] for unsupported formats.
    ///
    /// Returns [`Error::InvalidShmLayout`] for zero dimensions, invalid
    /// stride, arithmetic overflow, or sizes that Wayland cannot represent.
    pub fn new(format: WEnum<Format>, width: u32, height: u32, stride: u32) -> Result<Self, Error> {
        let format = ShmFormat::try_from(format)?;
        let size = PixelSize::try_from((width, height)).map_err(|_| Error::InvalidShmLayout)?;

        let packed = width.checked_mul(4).ok_or(Error::InvalidShmLayout)?;
        if stride < packed || !stride.is_multiple_of(4) {
            return Err(Error::InvalidShmLayout);
        }

        let pool_size = stride
            .checked_mul(height)
            .and_then(|bytes| i32::try_from(bytes).ok())
            .ok_or(Error::InvalidShmLayout)?;

        Ok(Self {
            format,
            size,
            stride,
            pool_size,
        })
    }

    pub const fn format(self) -> ShmFormat {
        self.format
    }

    pub const fn size(self) -> PixelSize {
        self.size
    }

    pub const fn stride(self) -> u32 {
        self.stride
    }

    /// Backing storage size in bytes, including row padding
    pub const fn pool_size(self) -> i32 {
        self.pool_size
    }
}

impl TryFrom<ShmRequirements> for ShmLayout {
    type Error = Error;

    fn try_from(requirements: ShmRequirements) -> Result<Self, Self::Error> {
        Self::new(
            requirements.format,
            requirements.width,
            requirements.height,
            requirements.stride,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_err;
    use rstest::rstest;
    use std::assert_matches;

    #[rstest]
    #[case(0, 1, 4)]
    #[case(1, 0, 4)]
    #[case(2, 1, 4)]
    #[case(1, 1, 6)]
    #[case(536_870_912, 1, 2_147_483_648)]
    #[case(1, 536_870_912, 4)]
    fn rejects_invalid_dimensions_stride_or_pool_size(
        #[case] width: u32,
        #[case] height: u32,
        #[case] stride: u32,
    ) {
        assert_matches!(
            assert_err!(ShmLayout::new(
                WEnum::Value(Format::Xrgb8888),
                width,
                height,
                stride
            )),
            Error::InvalidShmLayout
        );
    }
}
