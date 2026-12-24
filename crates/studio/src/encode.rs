use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodec {
    Av1,
}

impl VideoCodec {
    /// The `codec_name` ffprobe reports for a stream in this codec.
    pub fn name(self) -> &'static str {
        match self {
            VideoCodec::Av1 => "av1",
        }
    }
}

/// SVT-AV1 speed presets. Lower is slower and smaller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SvtAv1Preset {
    P0 = 0,
    P1,
    P2,
    P3,
    P4,
    P5,
    P6,
    P7,
    P8,
    P9,
    P10,
    P11,
    P12,
    P13,
}

/// Each encoder carries the options only it understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoEncoder {
    SvtAv1 { preset: SvtAv1Preset, crf: u8 },
}

impl VideoEncoder {
    fn args(self) -> [String; 6] {
        match self {
            VideoEncoder::SvtAv1 { preset, crf } => {
                ["-c:v", "libsvtav1", "-preset", &(preset as u8).to_string(), "-crf", &crf.to_string()]
                    .map(str::to_owned)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioEncoder {
    Opus { kbps: u32 },
}

impl AudioEncoder {
    fn args(self) -> [String; 4] {
        match self {
            AudioEncoder::Opus { kbps } => ["-c:a", "libopus", "-b:a", &format!("{kbps}k")].map(str::to_owned),
        }
    }
}

/// How a game's recordings are re-encoded at the `Compressed` step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeProfile {
    pub video: VideoEncoder,
    pub fps: u32,
    /// Frames between two keyframes, so the most a seek decodes before it shows a frame.
    pub keyframe_interval: u32,
    /// Taller sources are scaled down to this height. Shorter ones keep theirs.
    pub max_height: u32,
    pub audio: AudioEncoder,
}

impl EncodeProfile {
    /// FFmpeg output options, between the input and the output path. The output is MP4 that a
    /// browser can start playing before the whole file has loaded.
    pub fn ffmpeg_args(&self) -> Vec<String> {
        let mut args: Vec<String> = ["-map", "0:v:0", "-map", "0:a?"].map(str::to_owned).into();
        args.extend(self.encoder_args());
        args.extend(["-vf".to_owned(), self.scale_filter()]);
        args
    }

    /// The `-vf` filter that caps the height.
    pub fn scale_filter(&self) -> String {
        format!("scale=w=-2:h='min(ih,{})'", self.max_height)
    }

    /// Codecs, frame rate, keyframes and container options, without `-map` and the scale filter, for a
    /// command that builds its own filter graph.
    pub fn encoder_args(&self) -> Vec<String> {
        let mut args: Vec<String> = self.video.args().into();
        args.extend(["-g", &self.keyframe_interval.to_string(), "-r", &self.fps.to_string()].map(str::to_owned));
        args.extend(["-pix_fmt", "yuv420p"].map(str::to_owned));
        args.extend(self.audio.args());
        args.extend(["-movflags", "+faststart"].map(str::to_owned));
        args
    }
}

/// The video stream of a media file, as ffprobe reads it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VideoStream {
    /// FFmpeg's codec name, for example `av1` or `h264`.
    pub codec: String,
    /// Average frame rate.
    pub fps: f64,
    /// Of the video stream, or of the whole file when the container does not say.
    pub bitrate_bps: u64,
    pub width: u32,
    pub height: u32,
}

/// What a recording must already be for the server to keep it without re-encoding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecordingTarget {
    pub codec: VideoCodec,
    pub max_fps: f64,
    pub max_bitrate_bps: u64,
}

impl RecordingTarget {
    pub fn is_met_by(&self, video: &VideoStream) -> bool {
        video.codec == self.codec.name() && video.fps <= self.max_fps && video.bitrate_bps <= self.max_bitrate_bps
    }
}

pub(crate) const DOW4: EncodeProfile = EncodeProfile {
    video: VideoEncoder::SvtAv1 { preset: SvtAv1Preset::P8, crf: 35 },
    fps: 30,
    keyframe_interval: 240,
    max_height: 1080,
    audio: AudioEncoder::Opus { kbps: 96 },
};

pub(crate) const WOW: EncodeProfile = DOW4;

pub(crate) const LOL: EncodeProfile = DOW4;

/// 30 fps. Variable frame rate recorders average slightly above it, hence 31.
pub(crate) const DOW4_TARGET: RecordingTarget =
    RecordingTarget { codec: VideoCodec::Av1, max_fps: 31.0, max_bitrate_bps: 12_000_000 };

pub(crate) const WOW_TARGET: RecordingTarget = DOW4_TARGET;

pub(crate) const LOL_TARGET: RecordingTarget = DOW4_TARGET;
