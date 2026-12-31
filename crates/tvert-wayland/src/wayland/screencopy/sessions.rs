use crate::{
    Error, OutputId, Wayland,
    error::require,
    wayland::{
        screencopy::state::{ScreencopyState, ScreencopyStatus},
        shm::ShmBuffer,
    },
};
use tvert_image::CapturedImage;
use wayland_client::WEnum;
use wayland_protocols_wlr::screencopy::v1::client::zwlr_screencopy_frame_v1::Flags;

impl Wayland {
    /// Captures an output and returns an owned RGBA8 image oriented as displayed.
    ///
    /// Rows are ordered top-to-bottom without padding, and alpha is straight. The image keeps
    /// the output's physical resolution, with width and height exchanged for quarter-turn
    /// transforms. It remains valid after another capture or after this instance is dropped.
    ///
    /// The cursor is excluded.
    ///
    /// # Errors
    ///
    /// Returns
    /// - [`Error::MissingGlobal`] if the screencopy manager or SHM is unavailable;
    /// - [`Error::UnknownOutput`] if the output is no longer tracked;
    /// - [`Error::ScreencopyFailed`] if the compositor rejects or aborts the capture;
    /// - [`Error::ScreencopyShmUnavailable`] if no SHM buffer is advertised;
    /// - [`Error::Dispatch`] if communicating with the compositor fails;
    /// - [`Error::UnsupportedShmFormat`] or [`Error::InvalidShmLayout`] if the advertised SHM requirements cannot be used;
    /// - [`Error::ShmIo`] or [`Error::ImageAllocation`] if creating or reading the buffer fails;
    /// - [`Error::UnsupportedScreencopyFlags`] for flags this client cannot interpret;
    /// - [`Error::InvalidScreencopyState`] if the compositor completes a copy without reporting flags;
    /// - [`Error::UnsupportedOutputTransform`] or [`Error::Image`] if orienting the image fails.
    pub fn capture_output(&mut self, output_id: OutputId) -> Result<CapturedImage, Error> {
        let image = self.capture_buffer(output_id)?;

        let Some(output) = self.state.output_states.get(&output_id) else {
            return Err(Error::UnknownOutput(output_id));
        };

        Ok(image.transformed(output.displayed_transform()?)?)
    }

    pub(crate) fn capture_buffer(&mut self, output_id: OutputId) -> Result<CapturedImage, Error> {
        let manager = require(self.state.screencopy_manager.as_ref())?;
        let Some(output) = self.state.output_states.get(&output_id) else {
            return Err(Error::UnknownOutput(output_id));
        };

        let queue_handle = self.event_queue.handle();
        let frame = manager.capture_output(0, &output.proxy, &queue_handle, ());
        if let Some(previous) = self.state.screencopy.frame.take() {
            previous.destroy();
        }
        self.state.screencopy = ScreencopyState {
            output_id: Some(output_id),
            frame: Some(frame),
            ..Default::default()
        };

        loop {
            let capture = &mut self.state.screencopy;
            match capture.status {
                ScreencopyStatus::Pending | ScreencopyStatus::Copying => {
                    self.event_queue.blocking_dispatch(&mut self.state)?;
                }
                ScreencopyStatus::ReadyToCopy => {
                    let Some(requirements) = capture.buffer else {
                        capture.fail();
                        return Err(Error::ScreencopyShmUnavailable);
                    };
                    let frame = capture
                        .frame
                        .as_ref()
                        .ok_or(Error::InvalidScreencopyState)?;
                    let shm = require(self.state.shm.as_ref())?;
                    let buffer =
                        ShmBuffer::new(shm, &self.state.shm_formats, requirements, &queue_handle)?;

                    frame.copy(buffer.proxy());
                    capture.shm_buffer = Some(buffer);
                    capture.status = ScreencopyStatus::Copying;
                }
                ScreencopyStatus::Complete => {
                    let flags = match capture.flags {
                        Some(WEnum::Value(flags)) => flags,
                        Some(WEnum::Unknown(bits)) => {
                            return Err(Error::UnsupportedScreencopyFlags(bits));
                        }
                        None => return Err(Error::InvalidScreencopyState),
                    };
                    let buffer = capture
                        .shm_buffer
                        .take()
                        .ok_or(Error::InvalidScreencopyState)?;

                    return buffer.read_image(flags.contains(Flags::YInvert));
                }
                ScreencopyStatus::Failed => return Err(Error::ScreencopyFailed),
            }
        }
    }
}
