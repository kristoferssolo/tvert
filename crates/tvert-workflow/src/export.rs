use crate::{Error, destination::Destination};
use std::{io::BufWriter, path::PathBuf};
use tvert_image::{CapturedImage, write_png};

/// Saves an image as a PNG without replacing an existing file.
///
/// Returns the path of the created file.
///
/// # Errors
///
/// Returns [`Error::Pattern`] if the expanded path pattern is not a PNG file,
/// [`Error::CreateDirectory`] if creating its parent directories fails,
/// [`Error::FilenamesExhausted`] if every generated filename is taken, or
/// [`Error::EncodePng`] if encoding or writing fails.
pub fn save_png(destination: &Destination, image: &CapturedImage) -> Result<PathBuf, Error> {
    let (path, file) = destination.create()?;
    match write_png(BufWriter::new(file), image) {
        Ok(()) => Ok(path),
        Err(source) => Err(Error::EncodePng { path, source }),
    }
}
