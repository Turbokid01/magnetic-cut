//! Media engine: FFmpeg integration for probing, thumbnails, waveforms, proxies

use crate::model::*;
use ffmpeg_next as ffmpeg;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Media handle for loaded media
#[derive(Debug, Clone)]
pub struct MediaHandle {
    pub media_ref: MediaRef,
    pub format_context: Option<ffmpeg::format::context::Input>,
}

/// Proxy media reference
#[derive(Debug, Clone)]
pub struct ProxyRef {
    pub original_id: Uuid,
    pub proxy_path: String,
    pub proxy_media_ref: MediaRef,
}

/// Media engine for async media operations
pub struct MediaEngine {
    media_pool: Arc<RwLock<HashMap<Uuid, MediaRef>>>,
    proxy_cache: Arc<RwLock<HashMap<Uuid, ProxyRef>>>,
}

impl MediaEngine {
    pub fn new() -> Self {
        // Initialize FFmpeg
        ffmpeg::init().ok();

        Self {
            media_pool: Arc::new(RwLock::new(HashMap::new())),
            proxy_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Probe media file and create MediaRef
    pub async fn probe_media(&self, path: impl AsRef<Path>) -> Result<MediaRef, MediaError> {
        let path = path.as_ref();
        let mut ictx = ffmpeg::format::input(&path)?;

        let mut media_ref = MediaRef {
            id: Uuid::new_v4(),
            path: path.to_string_lossy().to_string(),
            media_type: MediaType::Video,
            duration: 0,
            metadata: MediaMetadata::default(),
        };

        // Determine media type from streams
        let mut has_video = false;
        let mut has_audio = false;
        let mut video_stream_idx = None;
        let mut audio_stream_idx = None;

        for (i, stream) in ictx.streams().enumerate() {
            match stream.parameters().medium() {
                ffmpeg::media::Type::Video => {
                    has_video = true;
                    video_stream_idx = Some(i);
                }
                ffmpeg::media::Type::Audio => {
                    has_audio = true;
                    audio_stream_idx = Some(i);
                }
                _ => {}
            }
        }

        media_ref.media_type = if has_video { MediaType::Video } else if has_audio { MediaType::Audio } else { MediaType::Image };

        // Get duration
        if let Some(duration) = ictx.duration() {
            media_ref.duration = (duration as f64 / ffmpeg::ffi::AV_TIME_BASE as f64 * self.get_frame_rate(&ictx, video_stream_idx) as f64) as FrameCount;
            media_ref.metadata.duration_seconds = Some(duration as f64 / ffmpeg::ffi::AV_TIME_BASE as f64);
        }

        // Extract metadata from first video stream
        if let Some(idx) = video_stream_idx {
            if let Some(stream) = ictx.stream(idx) {
                let params = stream.parameters();
                let codec = ffmpeg::codec::context::Context::from_parameters(params)?;
                let decoder = codec.decoder().video()?;

                media_ref.metadata.frame_rate = Some(self.get_frame_rate(&ictx, Some(idx)) as u32);
                media_ref.metadata.resolution = Some(Resolution {
                    width: decoder.width(),
                    height: decoder.height(),
                });
                media_ref.metadata.codec = Some(decoder.name().to_string());
            }
        }

        // Extract audio metadata
        if let Some(idx) = audio_stream_idx {
            if let Some(stream) = ictx.stream(idx) {
                let params = stream.parameters();
                let codec = ffmpeg::codec::context::Context::from_parameters(params)?;
                let decoder = codec.decoder().audio()?;

                media_ref.metadata.audio_channels = Some(decoder.channels() as u32);
            }
        }

        // Get bit rate
        if let Some(bit_rate) = ictx.bit_rate() {
            media_ref.metadata.bit_rate = Some(bit_rate as u64);
        }

        Ok(media_ref)
    }

    fn get_frame_rate(&self, ictx: &ffmpeg::format::context::Input, stream_idx: Option<usize>) -> f64 {
        if let Some(idx) = stream_idx {
            if let Some(stream) = ictx.stream(idx) {
                let rate = stream.avg_frame_rate();
                if rate.0 > 0 && rate.1 > 0 {
                    return rate.0 as f64 / rate.1 as f64;
                }
                let rate = stream.r_frame_rate();
                if rate.0 > 0 && rate.1 > 0 {
                    return rate.0 as f64 / rate.1 as f64;
                }
            }
        }
        30.0 // default
    }

    /// Add media to pool
    pub async fn add_media(&self, media_ref: MediaRef) -> Uuid {
        let id = media_ref.id;
        let mut pool = self.media_pool.write().await;
        pool.insert(id, media_ref);
        id
    }

    /// Get media from pool
    pub async fn get_media(&self, id: Uuid) -> Option<MediaRef> {
        let pool = self.media_pool.read().await;
        pool.get(&id).cloned()
    }

    /// Remove media from pool
    pub async fn remove_media(&self, id: Uuid) -> Option<MediaRef> {
        let mut pool = self.media_pool.write().await;
        pool.remove(&id)
    }

    /// List all media
    pub async fn list_media(&self) -> Vec<MediaRef> {
        let pool = self.media_pool.read().await;
        pool.values().cloned().collect()
    }

    /// Generate thumbnail at frame
    pub async fn generate_thumbnail(&self, media_id: Uuid, frame: FrameCount, target_width: u32) -> Result<Vec<u8>, MediaError> {
        let media = self.get_media(media_id).await.ok_or(MediaError::MediaNotFound)?;

        let mut ictx = ffmpeg::format::input(&media.path)?;
        let video_stream_idx = ictx.streams()
            .enumerate()
            .find(|(_, s)| s.parameters().medium() == ffmpeg::media::Type::Video)
            .map(|(i, _)| i)
            .ok_or(MediaError::NoVideoStream)?;

        let stream = ictx.stream(video_stream_idx).ok_or(MediaError::NoVideoStream)?;
        let params = stream.parameters();
        let codec = ffmpeg::codec::context::Context::from_parameters(params)?;
        let mut decoder = codec.decoder().video()?;

        let frame_rate = self.get_frame_rate(&ictx, Some(video_stream_idx));
        let target_ts = (frame as f64 / frame_rate * ffmpeg::ffi::AV_TIME_BASE as f64) as i64;

        // Seek to target frame
        ictx.seek(target_ts, ..target_ts)?;

        // Decode frames until we reach target
        for (stream, packet) in ictx.packets() {
            if stream.index() == video_stream_idx {
                decoder.send_packet(&packet)?;
                let mut decoded = ffmpeg::frame::Video::empty();
                while decoder.receive_frame(&mut decoded).is_ok() {
                    // Convert to RGB and scale
                    let mut scaler = ffmpeg::software::scaling::context::Context::get(
                        decoded.format(),
                        decoded.width(),
                        decoded.height(),
                        ffmpeg::format::Pixel::RGB24,
                        target_width,
                        (target_width as f64 * decoded.height() as f64 / decoded.width() as f64) as u32,
                        ffmpeg::software::scaling::flag::Flags::BILINEAR,
                    )?;

                    let mut rgb_frame = ffmpeg::frame::Video::empty();
                    scaler.run(&decoded, &mut rgb_frame)?;

                    // Encode to PNG
                    let mut buffer = Vec::new();
                    {
                        let mut encoder = image::codecs::png::PngEncoder::new(&mut buffer);
                        encoder.write_image(
                            rgb_frame.data(0),
                            rgb_frame.width(),
                            rgb_frame.height(),
                            image::ColorType::Rgb8,
                        )?;
                    }
                    return Ok(buffer);
                }
            }
        }

        Err(MediaError::FrameNotFound)
    }

    /// Generate waveform data (RMS values per time segment)
    pub async fn generate_waveform(&self, media_id: Uuid, samples: usize) -> Result<Vec<f32>, MediaError> {
        let media = self.get_media(media_id).await.ok_or(MediaError::MediaNotFound)?;

        let mut ictx = ffmpeg::format::input(&media.path)?;
        let audio_stream_idx = ictx.streams()
            .enumerate()
            .find(|(_, s)| s.parameters().medium() == ffmpeg::media::Type::Audio)
            .map(|(i, _)| i)
            .ok_or(MediaError::NoAudioStream)?;

        let stream = ictx.stream(audio_stream_idx).ok_or(MediaError::NoAudioStream)?;
        let params = stream.parameters();
        let codec = ffmpeg::codec::context::Context::from_parameters(params)?;
        let mut decoder = codec.decoder().audio()?;

        let mut all_samples = Vec::new();
        let mut resampler = ffmpeg::software::resampling::context::Context::get(
            decoder.format(),
            decoder.channel_layout(),
            decoder.rate(),
            ffmpeg::format::Sample::F32(decoder.format().is_planar()),
            decoder.channel_layout(),
            decoder.rate(),
        )?;

        for (stream, packet) in ictx.packets() {
            if stream.index() == audio_stream_idx {
                decoder.send_packet(&packet)?;
                let mut decoded = ffmpeg::frame::Audio::empty();
                while decoder.receive_frame(&mut decoded).is_ok() {
                    let mut resampled = ffmpeg::frame::Audio::empty();
                    resampler.run(&decoded, &mut resampled)?;

                    // Get samples as f32
                    let data = resampled.data(0);
                    if let Some(slice) = data.downcast_ref::<[f32]>() {
                        all_samples.extend_from_slice(slice);
                    }
                }
            }
        }

        if all_samples.is_empty() {
            return Ok(vec![0.0; samples]);
        }

        // Downsample to requested number of samples using RMS
        let chunk_size = (all_samples.len() as f64 / samples as f64).ceil() as usize;
        let mut waveform = Vec::with_capacity(samples);

        for chunk in all_samples.chunks(chunk_size) {
            let rms = (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
            waveform.push(rms.min(1.0));
        }

        // Pad or truncate to exact size
        waveform.resize(samples, 0.0);
        Ok(waveform)
    }

    /// Create proxy (lower resolution copy)
    pub async fn create_proxy(&self, media_id: Uuid, proxy_dir: impl AsRef<Path>) -> Result<ProxyRef, MediaError> {
        let media = self.get_media(media_id).await.ok_or(MediaError::MediaNotFound)?;

        let proxy_dir = proxy_dir.as_ref();
        std::fs::create_dir_all(proxy_dir)?;

        let proxy_name = format!("{}_proxy.mp4", media_id);
        let proxy_path = proxy_dir.join(&proxy_name);

        // Use FFmpeg to create proxy
        let output = std::process::Command::new("ffmpeg")
            .args([
                "-y",
                "-i", &media.path,
                "-vf", "scale=960:540", // Half HD
                "-c:v", "libx264",
                "-preset", "fast",
                "-crf", "28",
                "-c:a", "aac",
                "-b:a", "128k",
                proxy_path.to_str().unwrap(),
            ])
            .output()?;

        if !output.status.success() {
            return Err(MediaError::ProxyCreationFailed(String::from_utf8_lossy(&output.stderr).to_string()));
        }

        // Probe proxy
        let proxy_media = self.probe_media(&proxy_path).await?;

        let proxy_ref = ProxyRef {
            original_id: media_id,
            proxy_path: proxy_path.to_string_lossy().to_string(),
            proxy_media_ref: proxy_media,
        };

        let mut cache = self.proxy_cache.write().await;
        cache.insert(media_id, proxy_ref.clone());

        Ok(proxy_ref)
    }

    /// Get proxy if exists
    pub async fn get_proxy(&self, media_id: Uuid) -> Option<ProxyRef> {
        let cache = self.proxy_cache.read().await;
        cache.get(&media_id).cloned()
    }

    /// Check if proxy exists
    pub async fn has_proxy(&self, media_id: Uuid) -> bool {
        let cache = self.proxy_cache.read().await;
        cache.contains_key(&media_id)
    }
}

impl Default for MediaEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Media engine errors
#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("FFmpeg error: {0}")]
    Ffmpeg(#[from] ffmpeg_next::Error),
    #[error("Media not found")]
    MediaNotFound,
    #[error("No video stream in media")]
    NoVideoStream,
    #[error("No audio stream in media")]
    NoAudioStream,
    #[error("Frame not found")]
    FrameNotFound,
    #[error("Proxy creation failed: {0}")]
    ProxyCreationFailed(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image error: {0}")]
    Image(#[from] image::error::ImageError),
    #[error("Process error: {0}")]
    Process(#[from] std::io::Error),
}