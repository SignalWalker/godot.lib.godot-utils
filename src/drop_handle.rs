use godot::signal::ConnectHandle;

/// A [ConnectHandle] that disconnects itself when dropped.
#[repr(transparent)]
pub struct DropHandle(pub Option<ConnectHandle>);

impl Default for DropHandle {
    fn default() -> Self {
        Self::empty()
    }
}

impl Drop for DropHandle {
    fn drop(&mut self) {
        self.disconnect();
    }
}

impl From<ConnectHandle> for DropHandle {
    fn from(value: ConnectHandle) -> Self {
        Self::new(value)
    }
}

impl DropHandle {
    pub const fn new(handle: ConnectHandle) -> Self {
        Self(Some(handle))
    }

    pub const fn empty() -> Self {
        Self(None)
    }

    pub const fn take(&mut self) -> Option<ConnectHandle> {
        self.0.take()
    }

    pub fn is_connected(&self) -> bool {
        self.0.as_ref().is_some_and(ConnectHandle::is_connected)
    }

    pub fn disconnect(&mut self) {
        if let Some(handle) = self.0.take()
            && handle.is_connected()
        {
            handle.disconnect();
        }
    }
}
