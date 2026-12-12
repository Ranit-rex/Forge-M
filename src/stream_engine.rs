//! Rust-side contract for the existing StreamService action/state protocol.
//! The Android framework adapter will implement these commands using NDK/JNI; this module
//! contains no pretend capture success and never marks a stream live before encoder callbacks.

pub const ACTION_START_STREAM: &str = "app.streamforge.START_STREAM";
pub const ACTION_STOP_STREAM: &str = "app.streamforge.STOP_STREAM";
pub const ACTION_START_RECORDING: &str = "app.streamforge.START_RECORDING";
pub const ACTION_START_LOCAL_RECORDING: &str = "app.streamforge.START_LOCAL_RECORDING";
pub const ACTION_START_STUDIO_PREVIEW: &str = "app.streamforge.START_STUDIO_PREVIEW";
pub const ACTION_STOP_STUDIO_PREVIEW: &str = "app.streamforge.STOP_STUDIO_PREVIEW";
pub const ACTION_STOP_RECORDING: &str = "app.streamforge.STOP_RECORDING";
pub const ACTION_TOGGLE_RECORDING_PAUSE: &str = "app.streamforge.TOGGLE_RECORDING_PAUSE";
pub const ACTION_UPDATE_COLOR: &str = "app.streamforge.UPDATE_COLOR";
pub const ACTION_APPLY_SCENE: &str = "app.streamforge.APPLY_SCENE";
pub const ACTION_PREVIEW_SURFACE_READY: &str = "app.streamforge.PREVIEW_SURFACE_READY";
pub const ACTION_STOP_PREVIEW: &str = "app.streamforge.STOP_PREVIEW";
pub const ACTION_CHANGE_CAPTURE_SOURCE: &str = "app.streamforge.CHANGE_CAPTURE_SOURCE";
pub const ACTION_TOGGLE_MIC: &str = "app.streamforge.TOGGLE_MIC";
pub const ACTION_SET_LIVE_BITRATE: &str = "app.streamforge.SET_LIVE_BITRATE";
pub const ACTION_UPDATE_AUDIO_MIX: &str = "app.streamforge.UPDATE_AUDIO_MIX";
pub const EXTRA_SCENE_INDEX: &str = "scene_index";
pub const EXTRA_SCENE_JSON: &str = "scene_json";
pub const EXTRA_PREVIEW_GENERATION: &str = "preview_surface_generation";
pub const EXTRA_MIC_GAIN: &str = "audio_mic_gain";
pub const EXTRA_GAME_GAIN: &str = "audio_game_gain";
pub const EXTRA_COLOR_BRIGHTNESS: &str = "color_brightness";
pub const EXTRA_COLOR_CONTRAST: &str = "color_contrast";
pub const EXTRA_COLOR_SATURATION: &str = "color_saturation";
pub const EXTRA_COLOR_SHARPNESS: &str = "color_sharpness";
pub const EXTRA_RESULT_CODE: &str = "projection_result_code";
pub const EXTRA_RESULT_DATA: &str = "projection_result_data";
pub const EXTRA_ENDPOINT: &str = "stream_endpoint";
pub const EXTRA_WIDTH: &str = "stream_width";
pub const EXTRA_HEIGHT: &str = "stream_height";
pub const EXTRA_FPS: &str = "stream_fps";
pub const EXTRA_BITRATE: &str = "stream_bitrate";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamCommand {
    StartStream, StopStream, StartRecording, StartLocalRecording, StartStudioPreview,
    StopStudioPreview, StopRecording, ToggleRecordingPause, UpdateColor, ApplyScene,
    PreviewSurfaceReady, StopPreview, ChangeCaptureSource, ToggleMic, SetLiveBitrate, UpdateAudioMix,
}
impl StreamCommand {
    pub fn from_action(action:&str)->Option<Self>{
        Some(match action {
            ACTION_START_STREAM=>Self::StartStream, ACTION_STOP_STREAM=>Self::StopStream,
            ACTION_START_RECORDING=>Self::StartRecording, ACTION_START_LOCAL_RECORDING=>Self::StartLocalRecording,
            ACTION_START_STUDIO_PREVIEW=>Self::StartStudioPreview, ACTION_STOP_STUDIO_PREVIEW=>Self::StopStudioPreview,
            ACTION_STOP_RECORDING=>Self::StopRecording, ACTION_TOGGLE_RECORDING_PAUSE=>Self::ToggleRecordingPause,
            ACTION_UPDATE_COLOR=>Self::UpdateColor, ACTION_APPLY_SCENE=>Self::ApplyScene,
            ACTION_PREVIEW_SURFACE_READY=>Self::PreviewSurfaceReady, ACTION_STOP_PREVIEW=>Self::StopPreview,
            ACTION_CHANGE_CAPTURE_SOURCE=>Self::ChangeCaptureSource, ACTION_TOGGLE_MIC=>Self::ToggleMic,
            ACTION_SET_LIVE_BITRATE=>Self::SetLiveBitrate, ACTION_UPDATE_AUDIO_MIX=>Self::UpdateAudioMix,
            _=>return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamRequest { pub width:u32,pub height:u32,pub fps:u32,pub bitrate_bps:u32 }
impl Default for StreamRequest { fn default()->Self{Self{width:1280,height:720,fps:30,bitrate_bps:4_500_000}} }
impl StreamRequest {
    pub fn for_live(width:u32,height:u32,fps:u32,bitrate:u32)->Self{
        Self{width:width.clamp(320,3840),height:height.clamp(320,3840),fps:fps.clamp(24,60),bitrate_bps:bitrate.clamp(800_000,35_000_000)}
    }
    pub fn for_local_recording(width:u32,height:u32,fps:u32,bitrate:u32)->Self{
        Self{width:width.clamp(320,3840),height:height.clamp(320,3840),fps:fps.clamp(24,60),bitrate_bps:bitrate.clamp(1_000_000,25_000_000)}
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioMix { pub microphone_gain:f32,pub game_gain:f32 }
impl AudioMix { pub fn normalized(microphone_gain:f32,game_gain:f32)->Self{Self{microphone_gain:if microphone_gain.is_finite(){microphone_gain.clamp(0.0,2.0)}else{1.0},game_gain:if game_gain.is_finite(){game_gain.clamp(0.0,2.0)}else{1.0}}} }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorTuning { pub brightness:f32,pub contrast:f32,pub saturation:f32,pub sharpness:f32 }
impl ColorTuning { pub fn normalized(brightness:f32,contrast:f32,saturation:f32,sharpness:f32)->Self{Self{
    brightness:if brightness.is_finite(){brightness.clamp(0.8,1.35)}else{1.0},
    contrast:if contrast.is_finite(){contrast.clamp(0.8,1.4)}else{1.0},
    saturation:if saturation.is_finite(){saturation.clamp(0.0,2.0)}else{1.0},
    sharpness:if sharpness.is_finite(){sharpness.clamp(0.0,0.8)}else{0.0},
}} }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureMode { FullDisplay, SingleApp }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnginePhase {
    Idle,
    AwaitingPermission,
    Preparing,
    PreviewReady,
    Connecting,
    Live,
    Recording,
    LiveAndRecording,
    RecordingPaused,
    Reconnecting,
    Stopping,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineSnapshot {
    pub phase: EnginePhase,
    pub preview_ready: bool,
    pub streaming: bool,
    pub recording: bool,
    pub recording_paused: bool,
    pub microphone_muted: bool,
    pub bitrate_kbps: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub network_health: String,
    pub status: String,
    pub last_error: Option<String>,
}
impl Default for EngineSnapshot {
    fn default() -> Self {
        Self {
            phase: EnginePhase::Idle, preview_ready: false, streaming: false,
            recording: false, recording_paused: false, microphone_muted: false,
            bitrate_kbps: 0, width: 1280, height: 720, fps: 30,
            network_health: "Network monitoring".into(), status: "Ready".into(),
            last_error: None,
        }
    }
}

impl EngineSnapshot {
    pub fn permission_requested(&mut self) -> Result<(), &'static str> {
        if self.streaming || self.recording || self.preview_ready { return Err("capture is already active"); }
        self.phase = EnginePhase::AwaitingPermission;
        self.status = "Waiting for screen capture permission".into();
        self.last_error = None;
        Ok(())
    }
    pub fn permission_granted(&mut self) -> Result<(), &'static str> {
        if self.phase != EnginePhase::AwaitingPermission { return Err("no permission request is pending"); }
        self.phase = EnginePhase::Preparing;
        self.status = "Preparing capture and encoder".into();
        Ok(())
    }
    pub fn preview_prepared(&mut self, width: u32, height: u32, fps: u32) -> Result<(), &'static str> {
        if self.phase != EnginePhase::Preparing { return Err("capture engine is not preparing"); }
        self.preview_ready = true;
        self.width = width; self.height = height; self.fps = fps;
        self.phase = EnginePhase::PreviewReady;
        self.status = "Studio preview ready · not live".into();
        Ok(())
    }
    pub fn begin_connect(&mut self) -> Result<(), &'static str> {
        if !self.preview_ready || self.phase != EnginePhase::PreviewReady { return Err("studio preview is not ready"); }
        self.phase = EnginePhase::Connecting;
        self.status = "Connecting to streaming destination".into();
        Ok(())
    }
    /// Called only by the RTMP connection-success callback.
    pub fn connection_succeeded(&mut self) -> Result<(), &'static str> {
        if self.phase != EnginePhase::Connecting && self.phase != EnginePhase::Reconnecting {
            return Err("stream was not connecting");
        }
        self.streaming = true;
        self.phase = if self.recording { EnginePhase::LiveAndRecording } else { EnginePhase::Live };
        self.status = "LIVE".into();
        self.microphone_muted = false;
        Ok(())
    }
    pub fn recording_started(&mut self) {
        self.recording = true;
        self.recording_paused = false;
        // Recording may begin while RTMP is still connecting. Preserve that phase so
        // connection_succeeded() can complete and then expose LiveAndRecording.
        if self.streaming {
            self.phase = EnginePhase::LiveAndRecording;
        } else if self.phase != EnginePhase::Connecting && self.phase != EnginePhase::Reconnecting {
            self.phase = EnginePhase::Recording;
        }
        self.status = if self.streaming { "Recording locally".into() } else { "Recording screen locally".into() };
    }
    pub fn recording_paused(&mut self, paused: bool) -> Result<(), &'static str> {
        if !self.recording { return Err("there is no active recording"); }
        self.recording_paused = paused;
        self.phase = if paused { EnginePhase::RecordingPaused } else if self.streaming { EnginePhase::LiveAndRecording } else { EnginePhase::Recording };
        Ok(())
    }
    pub fn connection_failed(&mut self, reason: impl Into<String>, retrying: bool) {
        self.streaming = false;
        if retrying {
            self.phase = EnginePhase::Reconnecting;
            self.status = "Reconnecting".into();
            self.network_health = "Reconnecting to stream".into();
        } else {
            self.fail(reason);
        }
    }
    pub fn stop_stream(&mut self) {
        self.streaming = false;
        self.recording = false;
        self.recording_paused = false;
        self.preview_ready = false;
        self.phase = EnginePhase::Idle;
        self.status = "Stream stopped".into();
        self.bitrate_kbps = 0;
    }
    pub fn stop_recording(&mut self) {
        self.recording = false;
        self.recording_paused = false;
        self.phase = if self.streaming { EnginePhase::Live } else if self.preview_ready { EnginePhase::PreviewReady } else { EnginePhase::Idle };
        self.status = if self.streaming { "LIVE".into() } else { "Recording stopped".into() };
    }
    pub fn set_microphone_muted(&mut self, muted: bool) { self.microphone_muted = muted; }
    pub fn set_bitrate_reported(&mut self, bitrate_bps: u64) { self.bitrate_kbps = bitrate_bps / 1000; }
    pub fn fail(&mut self, reason: impl Into<String>) {
        let reason = reason.into();
        self.phase = EnginePhase::Failed;
        self.status = format!("Capture failed: {reason}");
        self.last_error = Some(reason);
        self.streaming = false;
        self.recording = false;
        self.recording_paused = false;
        self.preview_ready = false;
    }
}

/// Mirrors the existing StreamService thermal throttling thresholds.
pub fn thermal_bitrate_limit(active_bitrate: u32, thermal_status: ThermalStatus) -> Option<u32> {
    let factor = match thermal_status {
        ThermalStatus::None | ThermalStatus::Light | ThermalStatus::ModerateBelowThreshold => return None,
        ThermalStatus::Moderate => 0.85,
        ThermalStatus::Severe | ThermalStatus::Critical | ThermalStatus::Emergency | ThermalStatus::Shutdown => 0.70,
    };
    let reduced = ((active_bitrate as f32) * factor) as u32;
    let reduced = reduced.max(900_000);
    (reduced < active_bitrate).then_some(reduced)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalStatus { None, Light, ModerateBelowThreshold, Moderate, Severe, Critical, Emergency, Shutdown }

/// Mirrors the existing congestion controller's 20% downshift and 600 kbps floor.
pub fn congestion_bitrate_limit(active_bitrate: u32) -> u32 {
    ((active_bitrate as f32 * 0.80) as u32).max(600_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_is_not_reported_until_connection_callback() {
        let mut state=EngineSnapshot::default();
        state.permission_requested().unwrap(); state.permission_granted().unwrap();
        state.preview_prepared(1920,1080,30).unwrap(); state.begin_connect().unwrap();
        assert!(!state.streaming); assert_eq!(state.phase,EnginePhase::Connecting);
        state.connection_succeeded().unwrap(); assert!(state.streaming);
    }
    #[test]
    fn simultaneous_live_and_recording_is_preserved() {
        let mut state=EngineSnapshot::default();
        state.permission_requested().unwrap(); state.permission_granted().unwrap();
        state.preview_prepared(1280,720,30).unwrap(); state.begin_connect().unwrap();
        state.recording_started(); state.connection_succeeded().unwrap();
        assert_eq!(state.phase,EnginePhase::LiveAndRecording);
        state.stop_recording(); assert_eq!(state.phase,EnginePhase::Live);
    }
    #[test]
    fn thermal_and_network_reductions_match_existing_limits() {
        assert_eq!(thermal_bitrate_limit(4_000_000,ThermalStatus::Moderate),Some(3_400_000));
        assert_eq!(thermal_bitrate_limit(1_000_000,ThermalStatus::Severe),Some(900_000));
        assert_eq!(congestion_bitrate_limit(2_000_000),1_600_000);
        assert_eq!(congestion_bitrate_limit(500_000),600_000);
    }
    #[test]
    fn original_stream_service_actions_are_mapped_without_renaming() {
        assert_eq!(StreamCommand::from_action(ACTION_START_STREAM),Some(StreamCommand::StartStream));
        assert_eq!(StreamCommand::from_action(ACTION_START_STUDIO_PREVIEW),Some(StreamCommand::StartStudioPreview));
        assert_eq!(StreamCommand::from_action(ACTION_APPLY_SCENE),Some(StreamCommand::ApplyScene));
        assert_eq!(StreamCommand::from_action("unknown"),None);
        assert_eq!(EXTRA_RESULT_DATA,"projection_result_data");
        assert_eq!(EXTRA_ENDPOINT,"stream_endpoint");
    }
    #[test]
    fn stream_request_audio_and_color_values_use_original_limits() {
        let live=StreamRequest::for_live(100,5000,10,50_000_000);
        assert_eq!(live,StreamRequest{width:320,height:3840,fps:24,bitrate_bps:35_000_000});
        let local=StreamRequest::for_local_recording(1280,720,30,500_000);
        assert_eq!(local.bitrate_bps,1_000_000);
        assert_eq!(AudioMix::normalized(4.0,-1.0),AudioMix{microphone_gain:2.0,game_gain:0.0});
        assert_eq!(ColorTuning::normalized(0.2,2.0,3.0,-1.0),ColorTuning{brightness:0.8,contrast:1.4,saturation:2.0,sharpness:0.0});
    }

}
