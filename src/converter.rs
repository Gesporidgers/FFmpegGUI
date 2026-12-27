use std::{io, process::{Command, ExitStatus}};

use crate::ConvertOptions;

pub enum MediaType {
    Video,
    Audio,
}

/// Determine whether the input file is primarily audio or video.
///
/// Returns an error instead of panicking when `ffprobe` is missing or cannot
/// parse the file, so callers running inside UI callbacks stay alive.
pub fn analyze_input(input_file: &str) -> Result<MediaType, String> {
    let output = Command::new("ffprobe")
        .args([
            "-v", "quiet",
            "-print_format", "csv",
            "-show_entries", "stream=codec_type,codec_name",
            "-i", input_file,
        ])
        .output()
        .map_err(|e| format!("Не удалось запустить ffprobe: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(stdout.as_bytes());

    for record in rdr.records() {
        let record = record.map_err(|e| format!("Ошибка разбора вывода ffprobe: {e}"))?;
        // CSV columns: stream,<codec_name>,<codec_type>
        if let Some(codec_type) = record.get(2) {
            return Ok(if codec_type == "audio" {
                MediaType::Audio
            } else {
                MediaType::Video
            });
        }
    }

    Err("Не удалось определить тип файла: ffprobe не нашёл ни одного потока".into())
}

pub fn convert(input_file: &str, opt: ConvertOptions, dest_file: &str) -> io::Result<ExitStatus> {
    let video_bitrate_str = format!("{}{}", opt.bitrate_video as i32, opt.bitrate_video_m);
    let audio_bitrate_str = format!("{}{}", opt.bitrate_audio as i32, opt.bitrate_audio_m);
    match opt.ignored_stream.as_str() {
        "Нет" => {
            Command::new("ffmpeg")
                .args([
                    "-i", input_file,
                    "-c:v", if opt.video_codec.is_empty() { "copy" } else { &opt.video_codec },
                    "-c:a", if opt.audio_codec.is_empty() { "copy" } else { &opt.audio_codec },
                    if opt.bitrate_video != 0. { &video_bitrate_str } else { "" },
                    if opt.bitrate_audio != 0. { &audio_bitrate_str } else { "" },
                    &opt.additional,
                    dest_file,
                ]).spawn().and_then(|mut child| child.wait())
        }
        "Видео" => {
            Command::new("ffmpeg")
                .args([
                    "-i", input_file,
                    "-vn",
                    "-c:a", if opt.audio_codec.is_empty() { "copy" } else { &opt.audio_codec },
                    if opt.bitrate_audio != 0. { &audio_bitrate_str } else { "" },
                    &opt.additional,
                    dest_file,
                ]).spawn().and_then(|mut child| child.wait())
        }
        "Аудио" => {
            Command::new("ffmpeg")
                .args([
                    "-i", input_file,
                    "-an",
                    "-c:v", if opt.video_codec.is_empty() { "copy" } else { &opt.video_codec },
                    if opt.bitrate_video != 0. { &video_bitrate_str } else { "" },
                    &opt.additional,
                    dest_file,
                ]).spawn().and_then(|mut child| child.wait())
        }
        other => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Неизвестный режим игнорирования потока: {other}"),
        )),
    }
}
