use murmur_core::asr::{AsrEngine, ModelPaths};
use std::path::PathBuf;

/// End-to-end TinyASR integration test (run with `MURMUR_MODELS_DIR=... MURMUR_TEST_PCM=... cargo test -p murmur-core --release -- --ignored --nocapture`).
#[test]
#[ignore]
fn end_to_end_tinyasr_streaming_and_context() {
    let models_dir = PathBuf::from(
        std::env::var("MURMUR_MODELS_DIR")
            .unwrap_or_else(|_| "../../src-tauri/resources/models".to_string()),
    );
    let paths = ModelPaths::from_dir(&models_dir).expect("models not found");
    let engine = AsrEngine::load(&paths, 4).expect("failed to load TinyASR models");

    let pcm_path = std::env::var("MURMUR_TEST_PCM")
        .expect("set MURMUR_TEST_PCM to a 16 kHz mono f32le raw file");
    let bytes = std::fs::read(&pcm_path).expect("failed to read test PCM file");
    let samples: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();

    let custom_names = vec!["Murmur".to_string(), "TinyASR".to_string(), "Alex Morgan".to_string()];
    let mut session = engine
        .new_session(&custom_names, false)
        .expect("failed to create session");

    let mut partial_count = 0usize;
    let mut last_partial = String::new();
    // Feed in 100ms chunks (1600 samples at 16 kHz) to simulate live mic streaming
    for chunk in samples.chunks(1600) {
        if let Some(update) = session.push(chunk) {
            if !update.live_text.is_empty() {
                partial_count += 1;
                last_partial = update.live_text;
            }
        }
    }

    let final_text = session.finish();
    println!("Partial updates: {partial_count}");
    println!("Last partial: {last_partial}");
    println!("Final text: {final_text}");

    assert!(!final_text.trim().is_empty(), "Expected non-empty transcription");
}
