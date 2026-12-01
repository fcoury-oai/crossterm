use std::{io, time::Duration};

use super::internal::InternalEvent;
#[cfg(unix)]
use std::collections::VecDeque;

use super::InputDiscardStatus;

#[cfg(feature = "event-stream")]
use super::sys::Waker;

#[cfg(unix)]
pub(crate) mod unix;
#[cfg(windows)]
pub(crate) mod windows;

/// An interface for trying to read an `InternalEvent` within an optional `Duration`.
pub(crate) trait EventSource: Sync + Send {
    /// Tries to read an `InternalEvent` within the given duration.
    ///
    /// # Arguments
    ///
    /// * `timeout` - `None` block indefinitely until an event is available, `Some(duration)` blocks
    ///   for the given timeout
    ///
    /// Returns `Ok(None)` if there's no event available and timeout expires.
    fn try_read(&mut self, timeout: Option<Duration>) -> io::Result<Option<InternalEvent>>;

    /// Parses bytes consumed outside the source and appends their decoded events in order.
    #[cfg(unix)]
    fn buffer_input(&mut self, input: &[u8], events: &mut VecDeque<InternalEvent>);

    #[cfg(windows)]
    fn prepare_windows_framed_paste(
        &mut self,
        timeout: Duration,
    ) -> io::Result<Option<super::Win32InputMode>>;

    #[cfg(windows)]
    fn prepare_windows_input_handoff(&mut self, _timeout: Duration) -> io::Result<bool> {
        Ok(false)
    }

    #[cfg(unix)]
    fn expect_startup_color_replies(
        &mut self,
        _pending: super::PendingColorReplies,
        _timeout: Duration,
    ) {
    }

    #[cfg(unix)]
    fn buffer_input_with_pending_color_replies(
        &mut self,
        input: &[u8],
        pending: super::PendingColorReplies,
        timeout: Duration,
        events: &mut VecDeque<InternalEvent>,
    ) {
        self.expect_startup_color_replies(pending, timeout);
        self.buffer_input(input, events);
    }

    #[cfg(unix)]
    fn has_pending_escape(&self) -> bool {
        false
    }

    /// Discards buffered input while preserving incomplete control-sequence boundaries.
    fn discard_buffered_input(&mut self) -> InputDiscardStatus;

    /// Whether a query can be sent without inserting its response into a partial input frame.
    #[cfg(all(unix, feature = "event-stream"))]
    fn can_query(&self) -> bool;

    /// Remove matching responses already decoded into the source's local queue.
    #[cfg(all(unix, feature = "event-stream"))]
    fn discard_matching(&mut self, matches: fn(&InternalEvent) -> bool);

    /// Returns a `Waker` allowing to wake/force the `try_read` method to return `Ok(None)`.
    #[cfg(feature = "event-stream")]
    fn waker(&self) -> Waker;
}
