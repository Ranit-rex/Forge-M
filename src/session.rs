//! Core session state shared by Studio, recording and live-stream flows.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureState {
    Idle,
    PermissionPending,
    Preparing,
    Recording,
    Streaming,
    Paused,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub state: CaptureState,
    pub elapsed_seconds: u64,
    pub last_error: Option<String>,
}

impl Default for Session {
    fn default() -> Self {
        Self { state: CaptureState::Idle, elapsed_seconds: 0, last_error: None }
    }
}

impl Session {
    pub fn begin_permission_request(&mut self) -> Result<(), &'static str> {
        if self.state != CaptureState::Idle { return Err("session is already active"); }
        self.state = CaptureState::PermissionPending;
        self.last_error = None;
        Ok(())
    }

    pub fn permission_granted(&mut self) -> Result<(), &'static str> {
        if self.state != CaptureState::PermissionPending { return Err("permission was not requested"); }
        self.state = CaptureState::Preparing;
        Ok(())
    }

    pub fn capture_ready(&mut self, live: bool) -> Result<(), &'static str> {
        if self.state != CaptureState::Preparing { return Err("capture is not preparing"); }
        self.state = if live { CaptureState::Streaming } else { CaptureState::Recording };
        Ok(())
    }

    pub fn tick(&mut self, seconds: u64) {
        if matches!(self.state, CaptureState::Recording | CaptureState::Streaming) {
            self.elapsed_seconds = self.elapsed_seconds.saturating_add(seconds);
        }
    }

    pub fn fail(&mut self, reason: impl Into<String>) {
        self.state = CaptureState::Failed;
        self.last_error = Some(reason.into());
    }

    pub fn stop(&mut self) {
        self.state = CaptureState::Idle;
        self.elapsed_seconds = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_time_only_advances_during_capture() {
        let mut session = Session::default();
        session.tick(12);
        assert_eq!(session.elapsed_seconds, 0);
        session.begin_permission_request().unwrap();
        session.permission_granted().unwrap();
        session.capture_ready(false).unwrap();
        session.tick(5);
        assert_eq!(session.elapsed_seconds, 5);
    }
}
