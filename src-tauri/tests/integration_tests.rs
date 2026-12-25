use nova_downloader_lib::database::connection::Database;
use nova_downloader_lib::models::download::{DownloadItem, DownloadStatus, HistoryItem};
use nova_downloader_lib::models::settings::{AppSettings, HardwareCapabilities, HardwareEncoder};
use nova_downloader_lib::models::video::OutputFormat;
use nova_downloader_lib::services::downloader::parse_progress_line;
use nova_downloader_lib::services::ffmpeg::{build_aspect_ratio_filter, resolve_video_codec};
use nova_downloader_lib::services::metadata::parse_yt_dlp_json;
use nova_downloader_lib::utils::validation::{
    sanitize_filename, validate_format_id, validate_media_url, validate_timestamp,
};
use serde_json::json;

#[test]
fn test_url_validation_allows_public_https() {
    assert!(validate_media_url("https://example.com/watch?v=12345").is_ok());
    assert!(validate_media_url("http://media.example.org/video.mp4").is_ok());
}

#[test]
fn test_url_validation_blocks_injection_and_ssrf() {
    assert!(validate_media_url("--exec=calc.exe").is_err());
    assert!(validate_media_url("file:///C:/Windows/System32/cmd.exe").is_err());
    assert!(validate_media_url("http://localhost:8080/video").is_err());
    assert!(validate_media_url("http://127.0.0.1/secret").is_err());
    assert!(validate_media_url("http://192.168.1.10/cam").is_err());
    assert!(validate_media_url("https://example.com/test\n--exec").is_err());
}

#[test]
fn test_filename_sanitization_windows_safe() {
    assert_eq!(sanitize_filename("My:Video*Title? <2026>"), "My_Video_Title_ _2026_");
    assert_eq!(sanitize_filename("CON"), "_CON");
    assert_eq!(sanitize_filename("   ...  "), "nova_media");
}

#[test]
fn test_timestamp_and_format_id_validation() {
    assert!(validate_timestamp("00:01:25").is_ok());
    assert!(validate_timestamp("01:12:03.500").is_ok());
    assert!(validate_timestamp("1:2:3; rm -rf /").is_err());

    assert!(validate_format_id("137").is_ok());
    assert!(validate_format_id("248+251").is_ok());
    assert!(validate_format_id("137;calc").is_err());
}

#[test]
fn test_metadata_parser_blocks_drm_and_filters_available_qualities() {
    let drm_json = json!({
        "id": "drm1",
        "title": "Protected",
        "_has_drm": true
    });
    assert!(parse_yt_dlp_json("https://example.com/drm", &drm_json).is_err());

    let ok_json = json!({
        "id": "vid123",
        "title": "Sample Personal Video",
        "channel": "Creator Lab",
        "duration": 185.0,
        "thumbnail": "https://example.com/thumb.jpg",
        "formats": [
            { "format_id": "140", "ext": "m4a", "vcodec": "none", "acodec": "mp4a", "filesize": 3000000 },
            { "format_id": "136", "ext": "mp4", "height": 720, "fps": 30.0, "vcodec": "avc1", "acodec": "none", "filesize": 20000000 },
            { "format_id": "137", "ext": "mp4", "height": 1080, "fps": 60.0, "vcodec": "avc1", "acodec": "none", "filesize": 45000000 }
        ]
    });

    let meta = parse_yt_dlp_json("https://example.com/v", &ok_json).expect("valid metadata");
    assert_eq!(meta.available_qualities.len(), 2);
    assert_eq!(meta.available_qualities[0].label, "1080p");
    assert_eq!(meta.available_qualities[1].label, "720p");
    assert_eq!(meta.available_qualities[0].estimated_size_bytes, Some(48000000));
}

#[test]
fn test_progress_line_parser() {
    let line = "NOVA_PROG| 42.5%|5242880.0|18.0|42500000|100000000|NA";
    let (pct, speed, eta, dl, total) = parse_progress_line(line).expect("parsed");
    assert!((pct - 42.5).abs() < 0.01);
    assert_eq!(speed, 5242880);
    assert_eq!(eta, Some(18));
    assert_eq!(dl, 42500000);
    assert_eq!(total, Some(100000000));
}

#[test]
fn test_ffmpeg_hardware_fallback_and_filters() {
    let no_gpu = HardwareCapabilities {
        nvenc: false,
        qsv: false,
        amf: false,
        recommended: HardwareEncoder::Cpu,
    };
    assert_eq!(resolve_video_codec(&HardwareEncoder::Nvenc, &no_gpu), "libx264");
    assert_eq!(resolve_video_codec(&HardwareEncoder::Auto, &no_gpu), "libx264");

    let with_nvenc = HardwareCapabilities {
        nvenc: true,
        qsv: false,
        amf: false,
        recommended: HardwareEncoder::Nvenc,
    };
    assert_eq!(resolve_video_codec(&HardwareEncoder::Auto, &with_nvenc), "h264_nvenc");

    let blur_filter = build_aspect_ratio_filter("9:16", true).expect("9:16 blur");
    assert!(blur_filter.contains("boxblur"));
    assert!(blur_filter.contains("1080:1920"));

    assert!(build_aspect_ratio_filter("21:9", false).is_err());
}

#[test]
fn test_sqlite_migrations_duplicate_prevention_and_recovery() {
    let db = Database::open_in_memory().expect("in-memory sqlite");

    let item = DownloadItem {
        id: "dl-1".into(),
        url: "https://example.com/watch?v=abc".into(),
        title: "Test Clip".into(),
        channel: "Channel".into(),
        thumbnail_url: None,
        quality: "1080p".into(),
        format_id: Some("137".into()),
        format: OutputFormat::Mp4,
        status: DownloadStatus::Downloading,
        progress: 35.0,
        speed_bytes_per_sec: 1024,
        eta_seconds: Some(10),
        downloaded_bytes: 1000,
        total_bytes: Some(3000),
        output_dir: "C:\\Downloads".into(),
        file_path: None,
        error_message: None,
        created_at: "2026-12-25T00:00:00Z".into(),
        updated_at: "2026-12-25T00:00:00Z".into(),
    };

    db.insert_download(&item).expect("insert");
    assert!(db
        .has_active_duplicate(&item.url, "1080p", &OutputFormat::Mp4)
        .expect("dup check"));
    assert!(!db
        .has_active_duplicate(&item.url, "720p", &OutputFormat::Mp4)
        .expect("different quality"));

    let recovered = db.recover_unfinished_downloads().expect("recover");
    assert_eq!(recovered, 1);
    let after = db.get_download("dl-1").expect("get").expect("exists");
    assert_eq!(after.status, DownloadStatus::Paused);

    db.insert_history(&HistoryItem {
        id: "h-1".into(),
        url: item.url.clone(),
        title: "Completed Video".into(),
        channel: "Channel".into(),
        thumbnail_url: None,
        quality: "1080p".into(),
        format: OutputFormat::Mp4,
        file_size_bytes: 5_000_000,
        file_path: "C:\\Downloads\\Completed.mp4".into(),
        completed_at: "2026-12-25T01:00:00Z".into(),
    })
    .expect("insert history");

    let stats = db.get_dashboard_stats().expect("stats");
    assert_eq!(stats.completed_downloads, 1);
    assert_eq!(stats.total_downloaded_bytes, 5_000_000);

    let mut settings = AppSettings::default();
    settings.max_concurrent_downloads = 5;
    db.save_settings(&settings).expect("save settings");
    assert_eq!(db.get_settings().expect("read").max_concurrent_downloads, 5);
}
