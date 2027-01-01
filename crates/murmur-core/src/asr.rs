use crate::format::{format_words, join_live_text};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tinyasr::{DEFAULT_BEAM, Event, Models, Options, Session, Word};

#[derive(Debug, Clone)]
pub struct ModelPaths {
    pub asr: PathBuf,
    pub vad: PathBuf,
    pub para: Option<PathBuf>,
}

impl ModelPaths {
    /// Locate the bundled TinyASR models inside a directory.
    pub fn from_dir(dir: &Path) -> Result<Self, String> {
        let asr = dir.join("en-ru-uk.tzf");
        let vad = dir.join("silero_vad.onnx");
        let para_candidate = dir.join("tinypar.tpar");
        if !asr.exists() {
            return Err(format!("Missing ASR model: {}", asr.display()));
        }
        if !vad.exists() {
            return Err(format!("Missing VAD model: {}", vad.display()));
        }
        let para = para_candidate.exists().then_some(para_candidate);
        Ok(Self { asr, vad, para })
    }
}

/// Thread-safe loaded TinyASR engine (models loaded once, shared across sessions).
pub struct AsrEngine {
    models: Arc<Models>,
}

// Models is read-only after initialization and TinyASR documents that one Models instance
// can serve sessions from any thread.
unsafe impl Send for AsrEngine {}
unsafe impl Sync for AsrEngine {}

impl AsrEngine {
    pub fn load(paths: &ModelPaths, threads: usize) -> Result<Self, String> {
        let mut models = Models::load_file(&paths.asr, &paths.vad)
            .map_err(|e| format!("Failed to load TinyASR models: {e}"))?;
        if let Some(ref para) = paths.para {
            models
                .set_para_file(Some(para.as_path()))
                .map_err(|e| format!("Failed to load tinypar model: {e}"))?;
        }
        let n_threads = threads.clamp(1, 8);
        models.set_threads(n_threads);
        Ok(Self {
            models: Arc::new(models),
        })
    }

    pub fn new_session(&self, custom_names: &[String], preserve_paragraphs: bool) -> Result<LiveSession<'_>, String> {
        let mut opts = Options::default();
        opts.beam = DEFAULT_BEAM;
        let mut session = Session::new(&self.models, "en", opts)
            .map_err(|e| format!("Failed to start TinyASR session: {e}"))?;

        let phrases: Vec<&str> = custom_names
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if !phrases.is_empty() {
            session.set_context_phrases(&phrases, 0.0);
        }

        Ok(LiveSession {
            session,
            committed_words: Vec::new(),
            preserve_paragraphs,
        })
    }
}

#[derive(Debug, Clone)]
pub struct SessionUpdate {
    /// Full display text so far (committed + current partial).
    pub live_text: String,
    /// Newly finalized text chunk (if any) since the last update.
    pub committed_delta: Option<String>,
}

pub struct LiveSession<'a> {
    session: Session<'a>,
    committed_words: Vec<Word>,
    preserve_paragraphs: bool,
}

impl<'a> LiveSession<'a> {
    /// Feed 16 kHz mono f32 audio samples and get live partial/committed text updates.
    pub fn push(&mut self, samples: &[f32]) -> Option<SessionUpdate> {
        let events = self.session.push(samples);
        if events.is_empty() {
            return None;
        }
        let mut latest_open: Vec<Word> = Vec::new();
        let mut latest_tail: Vec<Word> = Vec::new();
        let mut new_committed: Vec<Word> = Vec::new();
        let mut changed = false;

        for ev in events {
            match ev {
                Event::Commit(words) => {
                    new_committed.extend(words.iter().cloned());
                    self.committed_words.extend(words);
                    latest_open.clear();
                    latest_tail.clear();
                    changed = true;
                }
                Event::Replace(words) => {
                    self.committed_words = words;
                    latest_open.clear();
                    latest_tail.clear();
                    changed = true;
                }
                Event::Partial { open, tail } => {
                    latest_open = open;
                    latest_tail = tail;
                    changed = true;
                }
                Event::Eou { .. } => {}
            }
        }

        if !changed {
            return None;
        }

        let committed_str = format_words(&self.committed_words, self.preserve_paragraphs);
        let live_text = join_live_text(&committed_str, &latest_open, &latest_tail);
        let committed_delta = if new_committed.is_empty() {
            None
        } else {
            let delta = format_words(&new_committed, self.preserve_paragraphs);
            (!delta.is_empty()).then_some(delta)
        };

        Some(SessionUpdate {
            live_text,
            committed_delta,
        })
    }

    /// Run TinyASR's final full-context pass + tinypar formatting and return the final text.
    pub fn finish(mut self) -> String {
        let events = self.session.finish();
        for ev in events {
            match ev {
                Event::Commit(words) => {
                    self.committed_words.extend(words);
                }
                Event::Replace(words) => {
                    self.committed_words = words;
                }
                _ => {}
            }
        }
        format_words(&self.committed_words, self.preserve_paragraphs)
    }
}
