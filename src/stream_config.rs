//! Stream quality and output-aspect rules ported from StreamForgeApp.kt.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamQuality {
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate: u32,
}

pub const QUALITY_OPTIONS: [StreamQuality; 7] = [
    StreamQuality { label: "4K Ultra HD · 30 FPS", width: 3840, height: 2160, fps: 30, bitrate: 18_000_000 },
    StreamQuality { label: "1440p QHD · 30 FPS", width: 2560, height: 1440, fps: 30, bitrate: 12_000_000 },
    StreamQuality { label: "1080p Full HD · 60 FPS", width: 1920, height: 1080, fps: 60, bitrate: 7_500_000 },
    StreamQuality { label: "1080p Full HD · 30 FPS", width: 1920, height: 1080, fps: 30, bitrate: 5_000_000 },
    StreamQuality { label: "720p HD · 60 FPS", width: 1280, height: 720, fps: 60, bitrate: 4_500_000 },
    StreamQuality { label: "720p HD · 30 FPS", width: 1280, height: 720, fps: 30, bitrate: 2_500_000 },
    StreamQuality { label: "480p Data Saver · 30 FPS", width: 854, height: 480, fps: 30, bitrate: 1_500_000 },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputAspect {
    pub id: &'static str,
    pub width: u32,
    pub height: u32,
}
pub const OUTPUT_ASPECTS: [OutputAspect; 10] = [
    OutputAspect { id: "16:9", width: 16, height: 9 },
    OutputAspect { id: "9:16", width: 9, height: 16 },
    OutputAspect { id: "1:1", width: 1, height: 1 },
    OutputAspect { id: "4:5", width: 4, height: 5 },
    OutputAspect { id: "5:4", width: 5, height: 4 },
    OutputAspect { id: "4:3", width: 4, height: 3 },
    OutputAspect { id: "3:2", width: 3, height: 2 },
    OutputAspect { id: "2:3", width: 2, height: 3 },
    OutputAspect { id: "3:4", width: 3, height: 4 },
    OutputAspect { id: "21:9", width: 21, height: 9 },
];

/// Mirrors outputDimensions: preserve the quality's long edge and round both dimensions down to even.
pub fn output_dimensions(quality: StreamQuality, aspect: OutputAspect) -> (u32, u32) {
    let long_edge = quality.width.max(quality.height);
    let (width, height) = if aspect.width >= aspect.height {
        (long_edge, (long_edge as f32 * aspect.height as f32 / aspect.width as f32) as u32)
    } else {
        ((long_edge as f32 * aspect.width as f32 / aspect.height as f32) as u32, long_edge)
    };
    ((width.max(2) / 2) * 2, (height.max(2) / 2) * 2)
}

pub fn quality_for_device(low_ram: bool, saved_index: usize) -> usize {
    let fallback = if low_ram { 6 } else { 5 };
    if saved_index < QUALITY_OPTIONS.len() { saved_index } else { fallback }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_quality_matches_existing_android_presets() {
        assert_eq!(QUALITY_OPTIONS[0].bitrate, 18_000_000);
        assert_eq!(QUALITY_OPTIONS[4].fps, 60);
        assert_eq!(QUALITY_OPTIONS[6].width, 854);
    }
    #[test]
    fn portrait_and_landscape_dimensions_match_existing_rules() {
        assert_eq!(output_dimensions(QUALITY_OPTIONS[3], OUTPUT_ASPECTS[0]), (1920,1080));
        assert_eq!(output_dimensions(QUALITY_OPTIONS[3], OUTPUT_ASPECTS[1]), (1080,1920));
        assert_eq!(output_dimensions(QUALITY_OPTIONS[3], OUTPUT_ASPECTS[2]), (1920,1920));
        assert_eq!(output_dimensions(QUALITY_OPTIONS[3], OUTPUT_ASPECTS[3]), (1536,1920));
    }
    #[test]
    fn low_ram_defaults_to_data_saver() {
        assert_eq!(quality_for_device(true, usize::MAX), 6);
        assert_eq!(quality_for_device(false, usize::MAX), 5);
    }
}
