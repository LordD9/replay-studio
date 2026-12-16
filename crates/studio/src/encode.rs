/// How a game's recordings are re-encoded at the `Compressed` step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeProfile {
    pub video_codec: &'static str,
    pub crf: u8,
    pub preset: &'static str,
    /// Taller sources are scaled down to this height. Shorter ones keep theirs.
    pub max_height: u32,
    pub audio_codec: &'static str,
    pub audio_kbps: u32,
}

impl EncodeProfile {
    /// FFmpeg output options, between the input and the output path. The output is MP4 that a
    /// browser can start playing before the whole file has loaded.
    pub fn ffmpeg_args(&self) -> Vec<String> {
        [
            "-map",
            "0:v:0",
            "-map",
            "0:a?",
            "-c:v",
            self.video_codec,
            "-crf",
            &self.crf.to_string(),
            "-preset",
            self.preset,
            "-vf",
            &format!("scale=w=-2:h='min(ih,{})'", self.max_height),
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            self.audio_codec,
            "-b:a",
            &format!("{}k", self.audio_kbps),
            "-movflags",
            "+faststart",
        ]
        .map(str::to_owned)
        .into()
    }
}

/// Provisional until measured on real recordings (#5).
pub(crate) const DOW4: EncodeProfile = EncodeProfile {
    video_codec: "libx264",
    crf: 28,
    preset: "veryfast",
    max_height: 1080,
    audio_codec: "aac",
    audio_kbps: 96,
};
