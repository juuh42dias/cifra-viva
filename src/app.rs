//! Janela principal do Cifra Viva: estado, eventos e composição da interface.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui::style::StyleModifier;
use eframe::egui::text::LayoutJob;
use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, ComboBox, CornerRadius, CursorIcon, FontId, Frame,
    Id, Layout, Margin, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Style,
    TextFormat, TopBottomPanel, Ui, UiBuilder, Vec2, ViewportCommand,
};

use crate::audio;
use crate::dsp::analyzer::{
    spawn_analyzer, AnalyzerEvent, ControlMsg, FrameAnalysis, RecognizedTrack,
};
use crate::dsp::pitch::PitchEstimate;
use crate::export::{build_export, write_export_to_downloads};
use crate::lyrics::{
    lyrics_for_track_blocking, search_lyrics_blocking, LyricsError, LyricsSearchResult,
    SongCandidate, SongSheet, SongSource,
};
use crate::music::chord::{chord_chroma, Chord, Chroma};
use crate::music::shapes::shape_for;
use crate::music::theory::{midi_note_name, solfege_label};
use crate::theme::{
    self, alpha, font, layout_job, paint_tracked, tracked_job, Weight, CARD, CARD_ALT, DANGER, INK,
    INK_WELL, LINE, LINE_SOFT, MUTED, MUTED_DARK, PAPER, PAPER_DEEP, PETROL, PETROL_LINE,
    PETROL_SOFT, SIGNAL, SIGNAL_DARK, SIGNAL_SOFT, SUN, SUN_SOFT, TEAL, TEAL_DARK, TEAL_SOFT,
    WHITE,
};
use crate::timeline::Timeline;
use crate::widgets::controls::{
    chip, draw_status_dot, search_input, ActionButton, ButtonStyle, ChipTone,
};
use crate::widgets::diagrams::{
    paint_chord_diagram, paint_chroma_bars, paint_tuner_dial, DialState,
};
use crate::widgets::icons::{paint_icon, paint_logo, paint_record, Icon};
use crate::widgets::lyrics::lyrics_view;
use crate::widgets::tablature::{route_strip, tablature_view};

const IDENTIFY_SECONDS: f32 = 7.0;
const CARD_RADIUS: u8 = 16;
const CARD_PAD: f32 = 18.0;

// ---------------------------------------------------------------------------
// Opções de linha de comando e modos de demonstração
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DemoMode {
    #[default]
    None,
    /// Tela completa: acorde C soando, exemplo de tablatura e letra com cifra.
    Live,
    /// Estados vazios (primeiro uso, sem microfone).
    Empty,
    /// Busca de letra em andamento.
    Loading,
    /// Erro de letra não encontrada.
    Error,
    /// Identificação por áudio em andamento.
    Identify,
    /// Estado ao vivo + busca real de "Legião Urbana Tempo Perdido" na internet.
    Online,
}

#[derive(Clone, Debug, Default)]
pub struct AppOptions {
    pub demo: DemoMode,
    pub screenshot: Option<PathBuf>,
}

// ---------------------------------------------------------------------------
// Estado auxiliar
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToastKind {
    Success,
    Info,
    Error,
}

struct Toast {
    message: String,
    kind: ToastKind,
    created: Instant,
    ttl: Duration,
}

#[derive(Clone, Debug)]
enum SearchRequest {
    Text(String),
    Track { artist: String, title: String },
}

#[derive(Clone, Debug)]
enum SearchState {
    Idle,
    Loading,
    Loaded,
    Error {
        title: String,
        detail: String,
        can_retry: bool,
    },
}

pub struct CifraVivaApp {
    // Áudio e análise
    listening: bool,
    audio_backend: Option<audio::AudioBackend>,
    pending_backend: Option<audio::AudioBackend>,
    analyzer_tx: Option<Sender<ControlMsg>>,
    event_rx: Option<Receiver<AnalyzerEvent>>,
    devices: Vec<String>,
    selected_device: Option<String>,
    device_scan_rx: Option<Receiver<Vec<String>>>,
    audio_starting: bool,
    pending_identify: bool,
    audio_error: Option<String>,

    // Leitura ao vivo
    current_chord: Option<Chord>,
    current_confidence: f32,
    pending_chord: Option<Chord>,
    current_score: f32,
    pitch: Option<PitchEstimate>,
    pitch_seen: Option<Instant>,
    chroma_target: Chroma,
    chroma_display: Chroma,
    rms: f32,
    db: f32,
    signal_active: bool,
    last_frame_at: Option<Instant>,

    // Linha do tempo e letra
    timeline: Timeline,
    tab_stick: bool,
    song: Option<SongSheet>,
    song_candidates: Vec<SongCandidate>,
    search_query: String,
    search_state: SearchState,
    search_rx: Option<Receiver<Result<LyricsSearchResult, LyricsError>>>,
    last_request: Option<SearchRequest>,
    identified_track: Option<RecognizedTrack>,
    lyrics_scroll_reset: bool,

    // Identificação
    identify_busy: bool,
    identify_progress: Option<(f32, f32)>,

    // Interface
    toast: Option<Toast>,
    screenshot_path: Option<PathBuf>,
    screenshot_requested: bool,
    screenshot_saved: bool,
    screenshot_ready_at: Instant,
    search_deadline: Instant,
}

impl CifraVivaApp {
    pub fn new(cc: &eframe::CreationContext<'_>, options: AppOptions) -> Self {
        let mut app = Self {
            listening: false,
            audio_backend: None,
            pending_backend: None,
            analyzer_tx: None,
            event_rx: None,
            devices: Vec::new(),
            selected_device: None,
            device_scan_rx: None,
            audio_starting: false,
            pending_identify: false,
            audio_error: None,
            current_chord: None,
            current_confidence: 0.0,
            pending_chord: None,
            current_score: 0.0,
            pitch: None,
            pitch_seen: None,
            chroma_target: [0.0; 12],
            chroma_display: [0.0; 12],
            rms: 0.0,
            db: -120.0,
            signal_active: false,
            last_frame_at: None,
            timeline: Timeline::new(),
            tab_stick: false,
            song: None,
            song_candidates: Vec::new(),
            search_query: String::new(),
            search_state: SearchState::Idle,
            search_rx: None,
            last_request: None,
            identified_track: None,
            lyrics_scroll_reset: false,
            identify_busy: false,
            identify_progress: None,
            toast: None,
            screenshot_path: options.screenshot,
            screenshot_requested: false,
            screenshot_saved: false,
            screenshot_ready_at: Instant::now() + Duration::from_millis(450),
            search_deadline: Instant::now() + Duration::from_secs(20),
        };
        if options.demo == DemoMode::Online {
            app.apply_demo(DemoMode::Live);
            let query = "Legião Urbana Tempo Perdido".to_string();
            app.start_search(query, &cc.egui_ctx);
        } else if options.demo != DemoMode::None {
            app.apply_demo(options.demo);
        } else {
            // A enumeração de microfones pode demorar no CoreAudio; roda fora da thread da interface.
            app.scan_devices(&cc.egui_ctx);
        }
        app
    }

    fn apply_demo(&mut self, mode: DemoMode) {
        // Estado "ao vivo" sintético, rotulado como exemplo na tablatura e na letra.
        let chord = Chord::from_symbol("C").expect("C");
        self.timeline = Timeline::example();
        self.timeline.update_current_duration(chord, 3_900);
        self.song = Some(SongSheet::example_peixe_vivo());
        self.song_candidates.clear();
        self.search_query = String::new();
        self.search_state = SearchState::Loaded;
        self.lyrics_scroll_reset = true;
        self.listening = true;
        self.current_chord = Some(chord);
        self.current_confidence = 0.94;
        self.current_score = 0.96;
        self.pending_chord = None;
        self.pitch = Some(PitchEstimate {
            frequency: 329.63,
            confidence: 0.97,
            midi: 64.05,
            nearest_midi: 64,
            cents: 5.0,
        });
        self.pitch_seen = Some(Instant::now());
        let mut chroma = chord_chroma(chord);
        let ghosts = [
            0.0, 0.06, 0.0, 0.05, 0.0, 0.08, 0.0, 0.0, 0.05, 0.0, 0.05, 0.0,
        ];
        for (v, g) in chroma.iter_mut().zip(ghosts.iter()) {
            if *v < 0.05 {
                *v = *g;
            }
        }
        self.chroma_target = chroma;
        self.chroma_display = chroma;
        self.rms = 0.14;
        self.db = -17.0;
        self.signal_active = true;
        self.tab_stick = false;
        self.search_query = "Peixe Vivo".to_string();
        self.identified_track = None;
        self.identify_busy = false;
        self.identify_progress = None;
        // Nome ilustrativo: nos modos de demonstração não consultamos o CoreAudio.
        self.devices = vec!["Microfone do sistema".to_string()];
        self.selected_device = None;

        match mode {
            DemoMode::Empty => {
                self.timeline = Timeline::new();
                self.song = None;
                self.search_state = SearchState::Idle;
                self.search_query.clear();
                self.listening = false;
                self.current_chord = None;
                self.current_confidence = 0.0;
                self.current_score = 0.0;
                self.pitch = None;
                self.pitch_seen = None;
                self.chroma_target = [0.0; 12];
                self.chroma_display = [0.0; 12];
                self.rms = 0.0;
                self.db = -120.0;
                self.signal_active = false;
            }
            DemoMode::Loading => {
                self.song = None;
                self.search_query = "Legião Urbana Tempo Perdido".to_string();
                self.search_state = SearchState::Loading;
            }
            DemoMode::Error => {
                self.song = None;
                self.search_query = "Asa Branca Luiz Gonzaga".to_string();
                self.search_state = SearchState::Error {
                    title: "Letra não disponível".to_string(),
                    detail: "Encontrei estas faixas, mas sem letra cadastrada: Luiz Gonzaga — Asa Branca; Luiz Gonzaga — Asa Branca (Ao Vivo). Tente outra versão ou outro artista.".to_string(),
                    can_retry: true,
                };
                self.last_request =
                    Some(SearchRequest::Text("Asa Branca Luiz Gonzaga".to_string()));
            }
            DemoMode::Identify => {
                self.song = None;
                self.search_state = SearchState::Idle;
                self.identify_busy = true;
                self.identify_progress = Some((3.4, IDENTIFY_SECONDS));
            }
            DemoMode::Online => {
                self.song = None;
                self.search_state = SearchState::Idle;
            }
            DemoMode::None | DemoMode::Live => {}
        }
    }

    fn toast(&mut self, message: impl Into<String>, kind: ToastKind, ttl_secs: f32) {
        self.toast = Some(Toast {
            message: message.into(),
            kind,
            created: Instant::now(),
            ttl: Duration::from_secs_f32(ttl_secs),
        });
    }

    // -----------------------------------------------------------------------
    // Áudio
    // -----------------------------------------------------------------------

    /// Enumera microfones em segundo plano; o CoreAudio pode levar segundos
    /// (ou travar) ao inspecionar dispositivos, e a janela nunca deve esperar.
    fn scan_devices(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.device_scan_rx = Some(rx);
        let ctx = ctx.clone();
        let _ = std::thread::Builder::new()
            .name("cifra-viva-devices".to_string())
            .spawn(move || {
                let devices = audio::list_input_devices();
                let _ = tx.send(devices);
                ctx.request_repaint();
            });
    }

    fn poll_devices(&mut self) {
        let received = self
            .device_scan_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        let Some(devices) = received else {
            return;
        };
        self.device_scan_rx = None;
        let current = self.selected_device.clone();
        let keep = current
            .as_ref()
            .is_some_and(|name| devices.iter().any(|d| d == name));
        let was_empty = self.devices.is_empty();
        self.devices = devices;
        if keep {
            // Mantém a escolha do usuário.
        } else if self.listening || self.audio_starting {
            // Um stream ativo pode continuar no dispositivo antigo; preserva o nome.
            if let Some(name) = current {
                if !self.devices.contains(&name) {
                    self.devices.insert(0, name);
                }
                self.selected_device = Some(self.devices[0].clone());
            } else {
                self.selected_device = self.devices.first().cloned();
            }
        } else {
            self.selected_device = self.devices.first().cloned();
        }
        if self.devices.is_empty() && was_empty && !self.listening && !self.audio_starting {
            self.toast(
                "Nenhum microfone encontrado. Conecte um microfone e verifique a permissão em Ajustes do Sistema › Privacidade e Segurança › Microfone.",
                ToastKind::Info,
                5.0,
            );
        }
    }

    /// Pede a abertura do microfone em segundo plano. O backend envia eventos
    /// de progresso; a interface continua respondendo enquanto isso.
    fn start_listening(&mut self, ctx: &egui::Context) {
        if self.audio_starting || (self.listening && self.analyzer_tx.is_some()) {
            return;
        }
        let device = self.selected_device.clone();
        self.pending_backend = Some(audio::spawn_input(device));
        self.audio_starting = true;
        self.audio_error = None;
        ctx.request_repaint();
    }

    fn poll_audio_start(&mut self, ctx: &egui::Context) {
        let Some(backend) = self.pending_backend.as_ref() else {
            return;
        };
        let event = match backend.events.try_recv() {
            Ok(event) => event,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                audio::AudioBackendEvent::Failed(audio::AudioError::Backend(
                    "a thread de áudio encerrou antes de abrir o microfone".to_string(),
                ))
            }
        };
        match event {
            audio::AudioBackendEvent::Ready(info) => {
                let mut backend = self.pending_backend.take().expect("backend pendente");
                self.audio_starting = false;
                match backend.take_chunks() {
                    Some(chunks) => {
                        self.audio_backend = Some(backend);
                        self.finish_start(info, chunks, ctx);
                    }
                    None => {
                        self.pending_identify = false;
                        self.identify_busy = false;
                        self.identify_progress = None;
                        let msg =
                            "Não foi possível iniciar o canal de áudio do microfone.".to_string();
                        self.audio_error = Some(msg.clone());
                        self.toast(msg, ToastKind::Error, 6.0);
                    }
                }
            }
            audio::AudioBackendEvent::Failed(err) => {
                self.pending_backend = None;
                self.audio_starting = false;
                self.pending_identify = false;
                self.identify_busy = false;
                self.identify_progress = None;
                let msg = err.to_string();
                self.audio_error = Some(msg.clone());
                self.toast(msg, ToastKind::Error, 7.0);
            }
            audio::AudioBackendEvent::RuntimeError(raw) => {
                let msg = audio::friendly_stream_error(&raw);
                self.pending_backend = None;
                self.audio_starting = false;
                self.pending_identify = false;
                self.identify_busy = false;
                self.identify_progress = None;
                self.audio_error = Some(msg.clone());
                self.toast(msg, ToastKind::Error, 7.0);
            }
        }
    }

    fn finish_start(
        &mut self,
        info: audio::MicInfo,
        chunks: Receiver<Vec<f32>>,
        ctx: &egui::Context,
    ) {
        let sample_rate = info.sample_rate;
        let resolved_name = info.device_name.clone();
        let (ctrl_tx, ctrl_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        spawn_analyzer(sample_rate, chunks, ctrl_rx, ev_tx);
        self.analyzer_tx = Some(ctrl_tx);
        self.event_rx = Some(ev_rx);
        self.listening = true;
        self.audio_starting = false;
        self.audio_error = None;
        self.identified_track = None;
        if !self.pending_identify {
            self.identify_busy = false;
            self.identify_progress = None;
        }
        self.current_chord = None;
        self.current_confidence = 0.0;
        self.current_score = 0.0;
        self.pending_chord = None;
        self.pitch = None;
        self.pitch_seen = None;
        self.chroma_target = [0.0; 12];
        self.signal_active = false;
        self.db = -120.0;
        self.rms = 0.0;
        self.last_frame_at = None;
        self.tab_stick = true;
        // Ao abrir de verdade, descarta o rótulo ilustrativo de demonstração.
        if self.devices.iter().any(|d| d == "Microfone do sistema") {
            self.devices.retain(|d| d != "Microfone do sistema");
        }
        if !self.devices.contains(&resolved_name) {
            self.devices.insert(0, resolved_name.clone());
        }
        self.selected_device = Some(resolved_name);
        if self.pending_identify {
            self.pending_identify = false;
            if let Some(tx) = self.analyzer_tx.as_ref() {
                if tx
                    .send(ControlMsg::StartIdentify {
                        seconds: IDENTIFY_SECONDS,
                    })
                    .is_ok()
                {
                    self.identify_busy = true;
                    self.identify_progress = Some((0.0, IDENTIFY_SECONDS));
                } else {
                    self.identify_busy = false;
                    self.identify_progress = None;
                }
            }
        }
        ctx.request_repaint();
    }

    fn cancel_start(&mut self) {
        self.pending_backend = None;
        self.audio_starting = false;
        self.pending_identify = false;
        self.identify_busy = false;
        self.identify_progress = None;
    }

    fn stop_listening(&mut self) {
        // Soltar o backend pede a parada da thread e destrói o stream fora daqui.
        self.audio_backend = None;
        self.pending_backend = None;
        self.audio_starting = false;
        if let Some(tx) = self.analyzer_tx.take() {
            let _ = tx.send(ControlMsg::Shutdown);
        }
        self.event_rx = None;
        self.listening = false;
        self.current_chord = None;
        self.current_confidence = 0.0;
        self.current_score = 0.0;
        self.pending_chord = None;
        self.pitch = None;
        self.pitch_seen = None;
        self.chroma_target = [0.0; 12];
        self.signal_active = false;
        self.db = -120.0;
        self.rms = 0.0;
        self.identify_busy = false;
        self.identify_progress = None;
        self.pending_identify = false;
    }

    fn start_identify(&mut self, ctx: &egui::Context) {
        if self.identify_busy {
            return;
        }
        if self.analyzer_tx.is_none() {
            // Se a escuta ainda não está ativa (ou é só demonstração), abre o microfone
            // e dispara a identificação assim que o stream começar.
            self.listening = false;
            self.pending_identify = true;
            self.identify_busy = true;
            self.identify_progress = Some((0.0, IDENTIFY_SECONDS));
            self.start_listening(ctx);
            return;
        }
        let Some(tx) = self.analyzer_tx.as_ref() else {
            return;
        };
        match tx.send(ControlMsg::StartIdentify {
            seconds: IDENTIFY_SECONDS,
        }) {
            Ok(()) => {
                self.identify_busy = true;
                self.identify_progress = Some((0.0, IDENTIFY_SECONDS));
                ctx.request_repaint();
            }
            Err(_) => {
                self.toast(
                    "A escuta foi interrompida. Inicie o microfone e tente de novo.",
                    ToastKind::Error,
                    4.0,
                );
            }
        }
    }

    fn poll_audio(&mut self, ctx: &egui::Context) {
        // Erros assíncronos do backend de captura (ex.: permissão revogada).
        let mut backend_error: Option<String> = None;
        let mut backend_closed = false;
        if let Some(backend) = self.audio_backend.as_ref() {
            loop {
                match backend.events.try_recv() {
                    Ok(audio::AudioBackendEvent::Ready(_)) => {}
                    Ok(audio::AudioBackendEvent::Failed(err)) => {
                        backend_error = Some(err.to_string());
                    }
                    Ok(audio::AudioBackendEvent::RuntimeError(raw)) => {
                        backend_error = Some(audio::friendly_stream_error(&raw));
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        backend_closed = true;
                        break;
                    }
                }
            }
        }
        if let Some(msg) = backend_error {
            self.stop_listening();
            self.audio_error = Some(msg.clone());
            self.toast(msg, ToastKind::Error, 7.0);
        } else if backend_closed && self.listening {
            self.stop_listening();
            let msg = "A captura de áudio foi encerrada inesperadamente. Inicie a escuta de novo."
                .to_string();
            self.audio_error = Some(msg.clone());
            self.toast(msg, ToastKind::Error, 6.0);
        }

        let events: Vec<AnalyzerEvent> = match self.event_rx.as_ref() {
            Some(rx) => rx.try_iter().collect(),
            None => return,
        };
        for event in events {
            self.handle_analyzer_event(event, ctx);
        }
    }

    fn handle_analyzer_event(&mut self, event: AnalyzerEvent, ctx: &egui::Context) {
        match event {
            AnalyzerEvent::Frame(frame) => self.apply_frame(frame),
            AnalyzerEvent::IdentifyProgress { elapsed_s, total_s } => {
                if self.listening {
                    self.identify_busy = true;
                    self.identify_progress = Some((elapsed_s, total_s));
                    ctx.request_repaint();
                }
            }
            AnalyzerEvent::IdentifyFinished(result) => {
                self.identify_busy = false;
                self.identify_progress = None;
                match result {
                    Ok(track) => {
                        if track.artist.trim().is_empty() && track.title.trim().is_empty() {
                            self.toast(
                                "A música foi reconhecida, mas sem artista e título legíveis.",
                                ToastKind::Error,
                                5.0,
                            );
                        } else {
                            self.toast(
                                format!("Música reconhecida: {} — {}", track.artist, track.title),
                                ToastKind::Success,
                                5.0,
                            );
                            self.identified_track = Some(track.clone());
                            self.start_track_lookup(track.artist, track.title, true, ctx);
                        }
                    }
                    Err(msg) => self.toast(msg, ToastKind::Error, 7.0),
                }
            }
        }
    }

    fn apply_frame(&mut self, frame: FrameAnalysis) {
        let now = Instant::now();
        self.last_frame_at = Some(now);
        self.current_score = frame.match_score;
        self.chroma_target = frame.chroma;
        self.signal_active = !frame.silent;
        self.db = frame.db;
        self.rms = frame.rms;
        self.current_chord = frame.current_chord;
        self.current_confidence = frame.current_confidence;
        self.pending_chord = frame.pending_chord;

        if let Some(chord) = frame.new_stable_chord {
            self.timeline
                .push_live(chord, frame.current_confidence.max(0.5), frame.at_ms);
            self.tab_stick = true;
            self.sync_song_chords();
            self.pitch = None;
            self.pitch_seen = None;
        } else if let Some(current) = frame.current_chord {
            self.timeline.update_current_duration(current, frame.at_ms);
        }

        if let Some(pitch) = frame.pitch {
            self.pitch = Some(pitch);
            self.pitch_seen = Some(now);
        } else {
            let stale = self
                .pitch_seen
                .is_none_or(|t| now.duration_since(t) > Duration::from_millis(340));
            if stale {
                self.pitch = None;
            }
        }
    }

    // -----------------------------------------------------------------------
    // Letra e busca
    // -----------------------------------------------------------------------

    fn begin_search_state(&mut self) {
        self.song = None;
        self.song_candidates.clear();
        self.search_state = SearchState::Loading;
        self.lyrics_scroll_reset = true;
    }

    fn start_search(&mut self, query: String, _ctx: &egui::Context) {
        let trimmed = query.trim().to_string();
        self.search_query = trimmed.clone();
        self.identified_track = None;
        self.last_request = Some(SearchRequest::Text(trimmed.clone()));
        if trimmed.is_empty() {
            self.song = None;
            self.song_candidates.clear();
            self.search_state = SearchState::Error {
                title: "Digite o nome de uma música".to_string(),
                detail: "Escreva o artista e o título, por exemplo: Legião Urbana Tempo Perdido."
                    .to_string(),
                can_retry: false,
            };
            return;
        }
        self.begin_search_state();
        self.search_deadline = Instant::now() + Duration::from_secs(20);
        let (tx, rx) = mpsc::channel();
        self.search_rx = Some(rx);
        std::thread::Builder::new()
            .name("cifra-viva-lyrics".to_string())
            .spawn(move || {
                let result = search_lyrics_blocking(&trimmed);
                let _ = tx.send(result);
            })
            .ok();
    }

    fn start_track_lookup(
        &mut self,
        artist: String,
        title: String,
        from_identification: bool,
        _ctx: &egui::Context,
    ) {
        let artist = artist.trim().to_string();
        let title = title.trim().to_string();
        if !from_identification {
            self.identified_track = None;
        }
        self.search_query = format!("{artist} {title}").trim().to_string();
        self.last_request = Some(SearchRequest::Track {
            artist: artist.clone(),
            title: title.clone(),
        });
        self.begin_search_state();
        self.search_deadline = Instant::now() + Duration::from_secs(20);
        let (tx, rx) = mpsc::channel();
        self.search_rx = Some(rx);
        std::thread::Builder::new()
            .name("cifra-viva-lyrics".to_string())
            .spawn(move || {
                let result = lyrics_for_track_blocking(&artist, &title);
                let _ = tx.send(result);
            })
            .ok();
    }

    fn retry_last_search(&mut self, ctx: &egui::Context) {
        match self.last_request.clone() {
            Some(SearchRequest::Text(text)) => self.start_search(text, ctx),
            Some(SearchRequest::Track { artist, title }) => {
                self.start_track_lookup(artist, title, false, ctx)
            }
            None => {}
        }
    }

    fn poll_search(&mut self) {
        let Some(rx) = self.search_rx.as_ref() else {
            return;
        };
        match rx.try_recv() {
            Ok(result) => {
                self.search_rx = None;
                // O screenshot devolve um quadro já apresentado; espera um pouco
                // para que a captura reflita o novo estado.
                self.screenshot_ready_at = Instant::now() + Duration::from_millis(450);
                match result {
                    Ok(LyricsSearchResult {
                        mut sheet,
                        candidates,
                    }) => {
                        if matches!(sheet.source, SongSource::LyricsOvh) {
                            sheet.set_detected_chords(&self.timeline.chords());
                        }
                        self.song = Some(sheet);
                        self.song_candidates = candidates;
                        self.search_state = SearchState::Loaded;
                        self.lyrics_scroll_reset = true;
                    }
                    Err(err) => {
                        let can_retry = !matches!(err, LyricsError::EmptyQuery);
                        let title = err.title().to_string();
                        let mut detail = err.detail();
                        if let Some(track) = &self.identified_track {
                            detail = format!(
                                "Música reconhecida: {} — {}. {}",
                                track.artist, track.title, detail
                            );
                        }
                        self.song = None;
                        self.song_candidates.clear();
                        self.search_state = SearchState::Error {
                            title,
                            detail,
                            can_retry,
                        };
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.search_rx = None;
                self.screenshot_ready_at = Instant::now() + Duration::from_millis(450);
                self.song = None;
                self.search_state = SearchState::Error {
                    title: "Não foi possível concluir a busca".to_string(),
                    detail: "A busca foi interrompida. Tente de novo.".to_string(),
                    can_retry: true,
                };
            }
        }
    }

    fn close_song(&mut self) {
        self.song = None;
        self.song_candidates.clear();
        self.search_rx = None;
        self.search_state = SearchState::Idle;
        self.identified_track = None;
        self.last_request = None;
    }

    fn load_example_song(&mut self) {
        self.song = Some(SongSheet::example_peixe_vivo());
        self.song_candidates.clear();
        self.search_state = SearchState::Loaded;
        self.search_query = "Peixe Vivo".to_string();
        self.identified_track = None;
        self.last_request = None;
        self.lyrics_scroll_reset = true;
        self.sync_song_chords();
    }

    fn sync_song_chords(&mut self) {
        if let Some(song) = self.song.as_mut() {
            if matches!(song.source, SongSource::LyricsOvh) {
                let chords = self.timeline.chords();
                song.set_detected_chords(&chords);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Tablatura e exportação
    // -----------------------------------------------------------------------

    fn load_example_timeline(&mut self) {
        self.timeline = Timeline::example();
        self.tab_stick = true;
        self.sync_song_chords();
        self.toast(
            "Exemplo sintético carregado: G · D · Em · C. Use o microfone para substituí-lo pelos seus acordes.",
            ToastKind::Info,
            5.0,
        );
    }

    fn clear_timeline(&mut self) {
        self.timeline.clear();
        self.tab_stick = false;
        self.sync_song_chords();
        if self.listening {
            self.toast(
                "Tablatura limpa. As próximas mudanças de acorde começam uma nova sequência.",
                ToastKind::Info,
                4.0,
            );
        }
    }

    fn export_text(&self) -> String {
        build_export(self.song.as_ref(), &self.timeline)
    }

    fn copy_all(&mut self, ctx: &egui::Context) {
        let text = self.export_text();
        ctx.copy_text(text);
        self.toast(
            "Tablatura e cifra copiadas para a área de transferência.",
            ToastKind::Success,
            3.5,
        );
    }

    fn export_all(&mut self) {
        let text = self.export_text();
        match write_export_to_downloads(&text) {
            Ok(path) => {
                let shown = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.display().to_string());
                self.toast(
                    format!("Arquivo salvo em Downloads/{shown}"),
                    ToastKind::Success,
                    5.0,
                );
            }
            Err(err) => self.toast(err, ToastKind::Error, 6.0),
        }
    }

    fn has_export_content(&self) -> bool {
        !self.timeline.is_empty() || self.song.is_some()
    }

    // -----------------------------------------------------------------------
    // Animação e screenshot
    // -----------------------------------------------------------------------

    fn animate(&mut self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);
        let k = 1.0 - (-dt * 13.0).exp();
        for i in 0..12 {
            let delta = self.chroma_target[i] - self.chroma_display[i];
            if delta.abs() > 0.0015 {
                self.chroma_display[i] += delta * k;
            } else {
                self.chroma_display[i] = self.chroma_target[i];
            }
        }
        // Se a captura parou de mandar quadros, o cromagrama esvazia sozinho.
        if self.listening && self.audio_backend.is_some() {
            let silent_for = self
                .last_frame_at
                .map(|t| t.elapsed() > Duration::from_millis(700))
                .unwrap_or(false);
            if silent_for {
                self.chroma_target = [0.0; 12];
                self.signal_active = false;
                self.pitch = None;
                self.current_chord = None;
                self.pending_chord = None;
                self.current_confidence = 0.0;
            }
        }
        if let Some(toast) = &self.toast {
            if toast.created.elapsed() >= toast.ttl {
                self.toast = None;
            }
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot_path.clone() else {
            return;
        };
        if self.screenshot_saved {
            return;
        }
        // Em buscas de demonstração, espera a resposta da internet antes de capturar.
        let waiting_for_search = self.search_rx.is_some() && Instant::now() < self.search_deadline;
        if !waiting_for_search
            && Instant::now() >= self.screenshot_ready_at
            && !self.screenshot_requested
        {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            ctx.request_repaint_after(Duration::from_millis(150));
            return;
        }
        if !self.screenshot_requested {
            ctx.request_repaint_after(Duration::from_millis(60));
            return;
        }
        let image = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            let [w, h] = image.size;
            let mut rgba = Vec::with_capacity(w * h * 4);
            for p in &image.pixels {
                rgba.extend_from_slice(&[p.r(), p.g(), p.b(), p.a()]);
            }
            match image::save_buffer(&path, &rgba, w as u32, h as u32, image::ColorType::Rgba8) {
                Ok(()) => eprintln!("screenshot salvo em {}", path.display()),
                Err(err) => eprintln!("falha ao salvar screenshot: {err}"),
            }
            self.screenshot_saved = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    // -----------------------------------------------------------------------
    // Interface
    // -----------------------------------------------------------------------

    fn render(&mut self, ctx: &egui::Context) {
        self.render_masthead(ctx);

        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(Margin::symmetric(24, 18)),
            )
            .show(ctx, |ui| {
                let avail_w = ui.available_width();
                let mut avail_h = ui.available_height();

                if let Some(msg) = self.audio_error.clone() {
                    let (used, dismissed) = render_error_banner(ui, avail_w, &msg);
                    if dismissed {
                        self.audio_error = None;
                    } else {
                        avail_h -= used;
                    }
                }

                let two_columns = avail_w >= 1020.0;
                if two_columns {
                    let gap = 18.0;
                    let right_w = (avail_w * 0.355).clamp(400.0, 505.0);
                    let left_w = avail_w - right_w - gap;
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.allocate_ui_with_layout(
                            Vec2::new(left_w, avail_h),
                            Layout::top_down(Align::Min),
                            |ui| {
                                self.left_column(ui, left_w, avail_h);
                            },
                        );
                        ui.add_space(gap);
                        ui.allocate_ui_with_layout(
                            Vec2::new(right_w, avail_h),
                            Layout::top_down(Align::Min),
                            |ui| {
                                self.right_column(ui, right_w, avail_h);
                            },
                        );
                    });
                } else {
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let right_w = avail_w.min(640.0);
                            self.right_column(ui, right_w, 600.0);
                            ui.add_space(16.0);
                            let hero_h = 244.0;
                            let left_h = hero_h + 16.0 + 92.0 + 16.0 + 380.0;
                            self.left_column(ui, right_w, left_h);
                        });
                }
            });

        self.render_toast(ctx);
    }

    fn render_masthead(&mut self, ctx: &egui::Context) {
        let mut toggle_listening = false;
        let mut refresh = false;
        let mut chosen_device: Option<String> = None;

        TopBottomPanel::top("masthead")
            .frame(
                Frame::new()
                    .fill(PETROL)
                    .inner_margin(Margin::symmetric(24, 15)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    paint_brand(ui);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        let (label, style, icon) = if self.audio_starting {
                            ("Cancelar abertura", ButtonStyle::HeaderLight, Icon::Stop)
                        } else if self.listening {
                            ("Parar escuta", ButtonStyle::HeaderLight, Icon::Stop)
                        } else {
                            ("Iniciar escuta", ButtonStyle::Primary, Icon::Mic)
                        };
                        if ActionButton::new(label)
                            .icon(icon)
                            .style(style)
                            .height(40.0)
                            .min_width(160.0)
                            .padding(15.0)
                            .show(ui)
                            .clicked()
                        {
                            toggle_listening = true;
                        }

                        if ActionButton::new("")
                            .icon(Icon::Refresh)
                            .style(ButtonStyle::HeaderGhost)
                            .height(40.0)
                            .padding(11.0)
                            .tooltip("Atualizar lista de microfones")
                            .show(ui)
                            .clicked()
                        {
                            refresh = true;
                        }

                        // Seletor de microfone com popup claro para leitura.
                        let popup_style = popup_menu_style(ui.ctx());
                        let selected_text = self
                            .selected_device
                            .clone()
                            .or_else(|| self.devices.first().cloned())
                            .unwrap_or_else(|| {
                                if self.device_scan_rx.is_some() {
                                    "Detectando microfones…".to_string()
                                } else {
                                    "Nenhum microfone".to_string()
                                }
                            });
                        let popup_font = font(Weight::Medium, 13.0);
                        ui.scope(|ui| {
                            let v = ui.visuals_mut();
                            let radius = CornerRadius::same(10);
                            for w in [
                                &mut v.widgets.inactive,
                                &mut v.widgets.hovered,
                                &mut v.widgets.open,
                                &mut v.widgets.active,
                            ] {
                                w.bg_fill = PETROL_SOFT;
                                w.weak_bg_fill = PETROL_SOFT;
                                w.bg_stroke = Stroke::new(1.0, PETROL_LINE);
                                w.fg_stroke = Stroke::new(1.2, WHITE);
                                w.corner_radius = radius;
                            }
                            v.widgets.hovered.bg_stroke = Stroke::new(1.0, alpha(WHITE, 90));
                            v.widgets.open.bg_stroke = Stroke::new(1.0, alpha(SUN, 190));
                            ui.spacing_mut().button_padding = Vec2::new(10.0, 10.0);
                            ui.spacing_mut().interact_size = Vec2::new(40.0, 40.0);
                            ui.spacing_mut().combo_width = 176.0;
                            ComboBox::from_id_salt("device_combo")
                                .width(176.0)
                                .selected_text(
                                    RichText::new(theme::truncate(
                                        ui,
                                        &selected_text,
                                        popup_font.clone(),
                                        128.0,
                                    ))
                                    .font(popup_font.clone())
                                    .color(WHITE),
                                )
                                .popup_style(popup_style)
                                .show_ui(ui, |ui| {
                                    ui.set_min_width(260.0);
                                    if self.devices.is_empty() {
                                        ui.label(
                                            RichText::new("Nenhum microfone encontrado")
                                                .font(font(Weight::Regular, 13.0))
                                                .color(MUTED),
                                        );
                                    }
                                    for device in &self.devices {
                                        let selected = self.selected_device.as_deref()
                                            == Some(device.as_str());
                                        let resp = ui.selectable_label(
                                            selected,
                                            RichText::new(device)
                                                .font(font(Weight::Medium, 13.0))
                                                .color(INK),
                                        );
                                        if resp.clicked() && !selected {
                                            chosen_device = Some(device.clone());
                                        }
                                    }
                                });
                        });

                        paint_status_pill(
                            ui,
                            self.listening,
                            self.audio_starting,
                            ctx.input(|i| i.time),
                        );
                    });
                });
            });

        if toggle_listening {
            if self.audio_starting {
                self.cancel_start();
            } else if self.listening {
                self.stop_listening();
            } else {
                self.start_listening(ctx);
            }
        }
        if refresh {
            self.scan_devices(ctx);
        }
        if let Some(device) = chosen_device {
            let changed = self.selected_device.as_deref() != Some(device.as_str());
            if changed {
                let was_listening = self.listening;
                let was_starting = self.audio_starting;
                if was_listening {
                    self.stop_listening();
                } else if was_starting {
                    self.cancel_start();
                }
                self.selected_device = Some(device);
                if was_listening || was_starting {
                    self.start_listening(ctx);
                }
            }
        }
    }

    fn left_column(&mut self, ui: &mut Ui, width: f32, height: f32) {
        ui.spacing_mut().item_spacing.y = 0.0;
        let gap = 16.0;
        let hero_h = (height * 0.33).clamp(232.0, 270.0);
        let chroma_h = 92.0;
        let tab_h = (height - hero_h - chroma_h - gap * 2.0).max(220.0);

        let tuner_w = (width * 0.36).clamp(258.0, 300.0);
        let chord_w = (width - tuner_w - gap).max(260.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            self.chord_card(ui, chord_w, hero_h);
            ui.add_space(gap);
            self.tuner_card(ui, tuner_w, hero_h);
        });
        ui.add_space(gap);
        self.chroma_card(ui, width, chroma_h);
        ui.add_space(gap);
        self.tab_card(ui, width, tab_h);
    }

    fn chord_card(&mut self, ui: &mut Ui, width: f32, height: f32) {
        let current = self.current_chord;
        let confidence = self.current_confidence;
        let pending = self.pending_chord;
        let listening = self.listening;
        let shape = current.map(shape_for);

        theme::card_frame(CARD_RADIUS, CARD_PAD)
            .show(ui, |ui| {
                let inner = Vec2::new(
                    (width - 2.0 * CARD_PAD - 2.0).max(80.0),
                    (height - 2.0 * CARD_PAD - 2.0).max(80.0),
                );
                let (rect, _) = ui.allocate_exact_size(inner, Sense::hover());
                let painter = ui.painter().clone();

                // Cabeçalho do cartão.
                painter.text(
                    Pos2::new(rect.left(), rect.top() + 8.0),
                    Align2::LEFT_CENTER,
                    "Acorde agora",
                    font(Weight::Bold, 15.0),
                    INK,
                );

                let diagram_w = (rect.width() * 0.34).clamp(118.0, 146.0);
                let diagram_rect = Rect::from_min_size(
                    Pos2::new(rect.right() - diagram_w, rect.top() + 26.0),
                    Vec2::new(diagram_w, (rect.height() - 50.0).clamp(104.0, 150.0)),
                );
                let left_w = (diagram_rect.left() - rect.left() - 12.0).max(120.0);

                if let Some(chord) = current {
                    // Selo de confiança.
                    let pct = (confidence * 100.0).round().clamp(0.0, 100.0) as i32;
                    let chip_text = format!("{pct}% de confiança");
                    let chip_font = font(Weight::MonoMedium, 10.5);
                    let chip_w = theme::measure(ui, &chip_text, chip_font.clone()) + 22.0;
                    let chip_rect = Rect::from_min_size(
                        Pos2::new(rect.right() - chip_w, rect.top() - 2.0),
                        Vec2::new(chip_w, 21.0),
                    );
                    let (chip_bg, chip_fg) = if confidence >= 0.68 {
                        (TEAL_SOFT, TEAL_DARK)
                    } else {
                        (SUN_SOFT, INK)
                    };
                    painter.rect_filled(chip_rect, CornerRadius::same(10), chip_bg);
                    painter.text(
                        chip_rect.center(),
                        Align2::CENTER_CENTER,
                        &chip_text,
                        chip_font,
                        chip_fg,
                    );

                    // Símbolo do acorde em tamanho grande, ajustado à largura.
                    let symbol = chord.symbol();
                    let base_font = font(Weight::Display, 100.0);
                    let measured = theme::measure(ui, &symbol, base_font.clone()).max(1.0);
                    let size = (100.0 * (left_w / measured)).clamp(46.0, 102.0);
                    let mut job = LayoutJob::default();
                    job.wrap.max_width = f32::INFINITY;
                    job.append(
                        &symbol,
                        0.0,
                        TextFormat {
                            font_id: font(Weight::Display, size),
                            color: INK,
                            extra_letter_spacing: -size * 0.02,
                            ..Default::default()
                        },
                    );
                    let galley = ui.fonts(|f| f.layout_job(job));
                    let symbol_pos = Pos2::new(rect.left(), rect.top() + 23.0);
                    painter.galley(symbol_pos, galley.clone(), INK);

                    let quality_y = symbol_pos.y + galley.size().y + 2.0;
                    painter.text(
                        Pos2::new(rect.left() + 2.0, quality_y),
                        Align2::LEFT_CENTER,
                        chord.quality.label_pt(),
                        font(Weight::Medium, 16.0),
                        MUTED,
                    );
                    painter.text(
                        Pos2::new(rect.left() + 2.0, quality_y + 23.0),
                        Align2::LEFT_CENTER,
                        format!("notas  {}", chord.tone_names()),
                        font(Weight::MonoMedium, 12.0),
                        INK,
                    );

                    if let Some(pending) = pending {
                        if pending != chord && listening {
                            painter.text(
                                Pos2::new(rect.left() + 2.0, rect.bottom() - 8.0),
                                Align2::LEFT_CENTER,
                                format!("a caminho: {}", pending.symbol()),
                                font(Weight::MonoMedium, 11.0),
                                SIGNAL_DARK,
                            );
                        }
                    }

                    if let Some(shape_ref) = shape.as_ref() {
                        paint_chord_diagram(&painter, diagram_rect, Some(shape_ref));
                        let caption = format!("{} · {}", shape_ref.position_label(), shape_ref.fret_string());
                        painter.text(
                            Pos2::new(diagram_rect.center().x, diagram_rect.bottom() + 2.0),
                            Align2::CENTER_TOP,
                            caption,
                            font(Weight::Mono, 10.0),
                            MUTED,
                        );
                        let tip = format!(
                            "{} · {} · cordas {} · pestana: {}",
                            chord.symbol(),
                            chord.quality.label_pt(),
                            shape_ref.fret_string(),
                            shape_ref
                                .barre
                                .map(|b| format!("casa {} ({})", b.fret, shape_ref.position_label()))
                                .unwrap_or_else(|| "não".to_string())
                        );
                        ui.interact(
                            diagram_rect.expand(4.0),
                            ui.id().with("diagram_tooltip"),
                            Sense::hover(),
                        )
                        .on_hover_text(tip);
                    }
                } else {
                    // Estados sem acorde: convite ou escuta em andamento.
                    let (title, desc) = if listening {
                        ("Escutando…", "Toque um acorde ou aproxime a caixa de som. O primeiro acorde estável aparece aqui, com diagrama e cifra.")
                    } else {
                        ("Pronto para ouvir", "Ligue o microfone e deixe a música tocar. O acorde, o diagrama e a cifra aparecem aqui.")
                    };
                    painter.text(
                        Pos2::new(rect.left(), rect.top() + 46.0),
                        Align2::LEFT_TOP,
                        title,
                        font(Weight::Bold, 29.0),
                        INK,
                    );
                    let desc_pos = Pos2::new(rect.left(), rect.top() + 88.0);
                    paint_wrapped(
                        &painter,
                        desc_pos,
                        left_w,
                        desc,
                        font(Weight::Regular, 14.0),
                        MUTED,
                    );
                    if let Some(pending) = pending {
                        if listening {
                            // Indicador discreto de candidato em confirmação.
                            let pulse = 0.55 + 0.45 * (ui.input(|i| i.time) * 4.0).sin().abs() as f32;
                            let dot_center = Pos2::new(rect.left() + 5.0, rect.bottom() - 16.0);
                            painter.circle_filled(dot_center, 4.0, alpha(SIGNAL, (pulse * 220.0) as u8));
                            painter.text(
                                Pos2::new(rect.left() + 16.0, rect.bottom() - 16.0),
                                Align2::LEFT_CENTER,
                                format!("confirmando {}…", pending.symbol()),
                                font(Weight::MonoMedium, 11.5),
                                SIGNAL_DARK,
                            );
                        }
                    }
                    paint_chord_diagram(&painter, diagram_rect, None);
                }
            });
    }

    fn tuner_card(&mut self, ui: &mut Ui, width: f32, height: f32) {
        let pitch = self.pitch.clone();
        let active_chord = self.current_chord;
        let listening = self.listening;
        let db = self.db;

        theme::card_frame(CARD_RADIUS, CARD_PAD)
            .show(ui, |ui| {
                let inner_w = (width - 2.0 * CARD_PAD - 2.0).max(80.0);
                let inner_h = (height - 2.0 * CARD_PAD - 2.0).max(80.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, inner_h), Sense::hover());
                let painter = ui.painter().clone();

                painter.text(
                    Pos2::new(rect.left(), rect.top() + 8.0),
                    Align2::LEFT_CENTER,
                    "Nota dominante",
                    font(Weight::Bold, 15.0),
                    INK,
                );

                let dial_size = ((inner_w - 4.0) * 0.49).clamp(102.0, 132.0);
                let dial_rect = Rect::from_min_size(
                    Pos2::new(rect.right() - dial_size, rect.top() + 28.0),
                    Vec2::splat(dial_size),
                );
                paint_tuner_dial(
                    &painter,
                    dial_rect,
                    &DialState {
                        pitch: pitch.as_ref(),
                        active_chord,
                        listening,
                    },
                );
                ui.interact(
                    dial_rect,
                    ui.id().with("dial_tooltip"),
                    Sense::hover(),
                )
                .on_hover_text(match &pitch {
                    Some(p) => format!(
                        "Nota dominante: {} · {:.1} Hz · {:+.0} cents",
                        midi_note_name(p.nearest_midi),
                        p.frequency,
                        p.cents
                    ),
                    None => "Mostrador de sintonia: cada marcação é um semitom; o ponteiro segue a nota mais forte.".to_string(),
                });

                let left_w = (dial_rect.left() - rect.left() - 8.0).max(70.0);
                if let Some(p) = pitch.as_ref() {
                    let name = midi_note_name(p.nearest_midi);
                    let base_font = font(Weight::Display, 46.0);
                    let measured = theme::measure(ui, &name, base_font).max(1.0);
                    let size = (46.0 * (left_w / measured)).clamp(30.0, 46.0);
                    painter.text(
                        Pos2::new(rect.left(), rect.top() + 34.0),
                        Align2::LEFT_TOP,
                        &name,
                        font(Weight::Display, size),
                        INK,
                    );
                    let line_y = rect.top() + 34.0 + size * 0.98 + 4.0;
                    let note_line = format!(
                        "{} · {} Hz",
                        solfege_label(p.nearest_midi % 12),
                        format_decimal(p.frequency, 1)
                    );
                    painter.text(
                        Pos2::new(rect.left() + 1.0, line_y),
                        Align2::LEFT_TOP,
                        theme::truncate(ui, &note_line, font(Weight::Mono, 11.5), left_w),
                        font(Weight::Mono, 11.5),
                        MUTED,
                    );
                    // Selo de desvio em cents.
                    let cents_text = format!("{:+.0} cents", p.cents);
                    let chip_font = font(Weight::MonoMedium, 11.0);
                    let chip_w = (theme::measure(ui, &cents_text, chip_font.clone()) + 16.0).min(left_w);
                    let chip_rect = Rect::from_min_size(
                        Pos2::new(rect.left(), line_y + 21.0),
                        Vec2::new(chip_w, 22.0),
                    );
                    let in_tune = p.cents.abs() <= 10.0;
                    painter.rect_filled(
                        chip_rect,
                        CornerRadius::same(7),
                        if in_tune { TEAL_SOFT } else { SUN_SOFT },
                    );
                    painter.text(
                        chip_rect.center(),
                        Align2::CENTER_CENTER,
                        &cents_text,
                        chip_font,
                        if in_tune { TEAL_DARK } else { INK },
                    );
                } else {
                    painter.text(
                        Pos2::new(rect.left(), rect.top() + 34.0),
                        Align2::LEFT_TOP,
                        "—",
                        font(Weight::Display, 46.0),
                        alpha(INK, 70),
                    );
                    let line_y = rect.top() + 92.0;
                    painter.text(
                        Pos2::new(rect.left() + 1.0, line_y),
                        Align2::LEFT_TOP,
                        if listening { "sem nota estável" } else { "sinal desligado" },
                        font(Weight::Mono, 11.5),
                        MUTED,
                    );
                }

                // Medidor de sinal.
                let meter_y = rect.bottom() - 8.0;
                painter.text(
                    Pos2::new(rect.left(), meter_y),
                    Align2::LEFT_CENTER,
                    "Sinal",
                    font(Weight::MonoMedium, 10.5),
                    MUTED,
                );
                let db_label = if listening && db > -82.0 {
                    format!("{:.0} dB", db)
                } else {
                    "— dB".to_string()
                };
                let db_font = font(Weight::Mono, 10.0);
                let db_w = theme::measure(ui, &db_label, db_font.clone());
                painter.text(
                    Pos2::new(rect.right(), meter_y),
                    Align2::RIGHT_CENTER,
                    &db_label,
                    db_font,
                    MUTED,
                );
                let bar_left = rect.left() + 36.0;
                let bar_right = (rect.right() - db_w - 8.0).max(bar_left + 20.0);
                let bar_rect = Rect::from_min_max(
                    Pos2::new(bar_left, meter_y - 3.0),
                    Pos2::new(bar_right, meter_y + 3.0),
                );
                painter.rect_filled(bar_rect, CornerRadius::same(3), INK_WELL);
                let level = if listening {
                    ((db + 58.0) / 58.0).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                if level > 0.01 {
                    let fill = Rect::from_min_max(
                        bar_rect.min,
                        Pos2::new(bar_rect.left() + bar_rect.width() * level, bar_rect.bottom()),
                    );
                    painter.rect_filled(fill, CornerRadius::same(3), TEAL);
                }
            });
    }

    fn chroma_card(&mut self, ui: &mut Ui, width: f32, height: f32) {
        let chroma = self.chroma_display;
        let chord = self.current_chord;
        let listening = self.listening;
        let chroma_pad_y = 10.0;
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, LINE))
            .corner_radius(CornerRadius::same(14))
            .shadow(theme::card_shadow())
            .inner_margin(Margin::symmetric(CARD_PAD as i8, chroma_pad_y as i8))
            .show(ui, |ui| {
                let inner_w = (width - 2.0 * CARD_PAD - 2.0).max(80.0);
                let inner_h = (height - 2.0 * chroma_pad_y - 2.0).max(50.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, inner_h), Sense::hover());
                let painter = ui.painter().clone();
                painter.text(
                    Pos2::new(rect.left(), rect.top() + 9.0),
                    Align2::LEFT_CENTER,
                    "Cromagrama",
                    font(Weight::Bold, 14.5),
                    INK,
                );
                let caption = if let Some(chord) = chord {
                    format!("Energia por nota · tons de {}", chord.symbol())
                } else if listening {
                    "Energia por nota · aguardando som".to_string()
                } else {
                    "Energia por nota · 12 classes de altura".to_string()
                };
                painter.text(
                    Pos2::new(rect.right(), rect.top() + 9.0),
                    Align2::RIGHT_CENTER,
                    caption,
                    font(Weight::Regular, 12.0),
                    MUTED,
                );
                let bars_rect = Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + 21.0),
                    Pos2::new(rect.right(), rect.bottom()),
                );
                paint_chroma_bars(&painter, bars_rect, &chroma, chord);
            });
    }

    fn tab_card(&mut self, ui: &mut Ui, width: f32, height: f32) {
        let mut copied = false;
        let mut exported = false;
        let mut cleared = false;
        let mut load_example = false;

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, LINE))
            .corner_radius(CornerRadius::same(CARD_RADIUS))
            .shadow(theme::card_shadow())
            .inner_margin(Margin::same(0))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.set_min_size(Vec2::new((width - 2.0).max(80.0), (height - 2.0).max(80.0)));
                ui.set_max_size(Vec2::new((width - 2.0).max(80.0), (height - 2.0).max(80.0)));
                let outer_w = ui.available_width();

                // Cabeçalho do cartão.
                Frame::new()
                    .inner_margin(Margin {
                        left: 18,
                        right: 18,
                        top: 14,
                        bottom: 10,
                    })
                    .show(ui, |ui| {
                        ui.set_width((outer_w - 36.0).max(80.0));
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    ui.label(
                                        RichText::new("Tablatura")
                                            .font(font(Weight::Bold, 20.0))
                                            .color(INK),
                                    );
                                    if self.timeline.is_example() {
                                        paint_tag(ui, "Exemplo", SUN_SOFT, INK);
                                    }
                                });
                                let subtitle = if self.timeline.is_example() {
                                    "Progressão sintética de demonstração · afinação E A D G B E"
                                } else {
                                    "Uma coluna por mudança de acorde · afinação E A D G B E"
                                };
                                ui.label(
                                    RichText::new(subtitle)
                                        .font(font(Weight::Regular, 12.0))
                                        .color(MUTED),
                                );
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let has_any = self.has_export_content();
                                let has_timeline = !self.timeline.is_empty();
                                let export_tip = if has_any {
                                    "Salva tablatura e cifra em ~/Downloads"
                                } else {
                                    "Ainda não há tablatura nem letra para exportar"
                                };
                                if ActionButton::new("Exportar .txt")
                                    .icon(Icon::Download)
                                    .style(ButtonStyle::Secondary)
                                    .compact()
                                    .tooltip(export_tip)
                                    .enabled(has_any)
                                    .show(ui)
                                    .clicked()
                                {
                                    exported = true;
                                }
                                if ActionButton::new("Copiar")
                                    .icon(Icon::Copy)
                                    .style(ButtonStyle::Secondary)
                                    .compact()
                                    .tooltip("Copia tablatura e cifra como texto")
                                    .enabled(has_any)
                                    .show(ui)
                                    .clicked()
                                {
                                    copied = true;
                                }
                                if ActionButton::new("Limpar")
                                    .icon(Icon::Trash)
                                    .style(ButtonStyle::DangerGhost)
                                    .compact()
                                    .tooltip("Limpa a sequência de acordes")
                                    .enabled(has_timeline)
                                    .show(ui)
                                    .clicked()
                                {
                                    cleared = true;
                                }
                            });
                        });
                    });

                // Divisória.
                let (line_rect, _) = ui.allocate_exact_size(Vec2::new(outer_w, 1.0), Sense::hover());
                ui.painter().line_segment(
                    [line_rect.left_center(), line_rect.right_center()],
                    Stroke::new(1.0, LINE_SOFT),
                );

                let body_h = ui.available_height().max(40.0);
                if self.timeline.is_empty() {
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(outer_w, body_h),
                        Sense::hover(),
                    );
                    let painter = ui.painter().clone();
                    let center_x = rect.center().x;
                    let block_top = rect.top() + ((body_h - 170.0) * 0.42).max(6.0);

                    // Título e descrição do estado vazio.
                    painter.text(
                        Pos2::new(center_x, block_top + 14.0),
                        Align2::CENTER_CENTER,
                        "A tablatura nasce aqui",
                        font(Weight::Bold, 22.0),
                        INK,
                    );
                    let desc = "Comece a escutar e toque alguns acordes. Cada mudança estável vira uma coluna de seis cordas, pronta para copiar ou exportar.";
                    let mut job = LayoutJob::default();
                    job.wrap.max_width = 430.0_f32.min(outer_w - 60.0).max(160.0);
                    job.append(
                        desc,
                        0.0,
                        TextFormat {
                            font_id: font(Weight::Regular, 13.5),
                            color: MUTED,
                            ..Default::default()
                        },
                    );
                    let galley = layout_job(ui, job);
                    let desc_w = galley.size().x;
                    painter.galley(
                        Pos2::new(center_x - desc_w * 0.5, block_top + 36.0),
                        galley,
                        MUTED,
                    );

                    let button_rect = Rect::from_center_size(
                        Pos2::new(center_x, block_top + 128.0),
                        Vec2::new(250.0, 40.0),
                    );
                    ui.scope_builder(
                        UiBuilder::new()
                            .max_rect(button_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| {
                            ui.add_space((button_rect.width() - 186.0 * 0.5).max(0.0));
                            if ActionButton::new("Carregar exemplo")
                                .icon(Icon::Music)
                                .style(ButtonStyle::Sun)
                                .height(38.0)
                                .padding(16.0)
                                .tooltip("Preenche a tablatura com uma progressão sintética G · D · Em · C")
                                .show(ui)
                                .clicked()
                            {
                                load_example = true;
                            }
                        },
                    );
                } else {
                    let stick = self.tab_stick;
                    let active = self.current_chord;
                    // Em janelas baixas, a tablatura inteira (seis cordas) tem prioridade
                    // sobre o percurso; o percurso reaparece quando há altura confortável.
                    let strip_h = 82.0;
                    let show_strip = body_h >= strip_h + 36.0 + 160.0;
                    let tab_area_h = if show_strip {
                        (body_h - strip_h - 36.0).max(70.0)
                    } else {
                        (body_h - 14.0).max(70.0)
                    };
                    Frame::new()
                        .inner_margin(Margin {
                            left: 18,
                            right: 12,
                            top: 8,
                            bottom: if show_strip { 0 } else { 4 },
                        })
                        .show(ui, |ui| {
                            ui.set_width((outer_w - 30.0).max(80.0));
                            tablature_view(ui, &self.timeline, active, stick, tab_area_h);
                        });
                    if show_strip {
                        // Divisória fina entre a tablatura e o percurso.
                        let (divider, _) = ui.allocate_exact_size(
                            Vec2::new((outer_w - 36.0).max(10.0), 1.0),
                            Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [divider.left_center(), divider.right_center()],
                            Stroke::new(1.0, LINE_SOFT),
                        );
                        Frame::new()
                            .inner_margin(Margin {
                                left: 18,
                                right: 18,
                                top: 8,
                                bottom: 4,
                            })
                            .show(ui, |ui| {
                                route_strip(
                                    ui,
                                    &self.timeline,
                                    active,
                                    (outer_w - 36.0).max(80.0),
                                );
                            });
                    }
                }
            });

        if copied {
            let ctx = ui.ctx().clone();
            self.copy_all(&ctx);
        }
        if exported {
            self.export_all();
        }
        if cleared {
            self.clear_timeline();
        }
        if load_example {
            self.load_example_timeline();
        }
    }

    fn right_column(&mut self, ui: &mut Ui, width: f32, height: f32) {
        let ctx = ui.ctx().clone();
        // Ações simples são guardadas em variáveis e executadas após o fechamento do cartão.
        let mut submit_search = false;
        let mut identify_clicked = false;
        let mut close_clicked = false;
        let mut retry_clicked = false;
        let mut example_clicked = false;
        let mut quick_query: Option<String> = None;
        let mut alt_choice: Option<SongCandidate> = None;

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, LINE))
            .corner_radius(CornerRadius::same(CARD_RADIUS))
            .shadow(theme::card_shadow())
            .inner_margin(Margin::same(0))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.set_min_size(Vec2::new((width - 2.0).max(80.0), (height - 2.0).max(80.0)));
                ui.set_max_size(Vec2::new((width - 2.0).max(80.0), (height - 2.0).max(80.0)));
                let outer_w = ui.available_width();

                // -----------------------------------------------------------------
                // Cabeçalho: título, busca e identificação
                // -----------------------------------------------------------------
                Frame::new()
                    .inner_margin(Margin {
                        left: 18,
                        right: 18,
                        top: 14,
                        bottom: 10,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let inner_w = (outer_w - 36.0).max(80.0);
                        ui.set_width(inner_w);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Música & letra")
                                    .font(font(Weight::Bold, 20.0))
                                    .color(INK),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let has_content = self.song.is_some()
                                    || !matches!(self.search_state, SearchState::Idle);
                                if has_content
                                    && ActionButton::new("Fechar")
                                        .icon(Icon::Close)
                                        .style(ButtonStyle::Ghost)
                                        .compact()
                                        .tooltip("Fechar letra e voltar à busca")
                                        .show(ui)
                                        .clicked()
                                {
                                    close_clicked = true;
                                }
                            });
                        });
                        ui.add_space(9.0);

                        // Campo de busca + botão.
                        let btn_w = 94.0;
                        let gap = 8.0;
                        let input_w = (inner_w - btn_w - gap).max(120.0);
                        let loading = matches!(self.search_state, SearchState::Loading);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            let res = search_input(
                                ui,
                                "song_search",
                                &mut self.search_query,
                                "Música ou artista",
                                input_w,
                            );
                            if res.submitted {
                                submit_search = true;
                            }
                            if ActionButton::new("Buscar")
                                .icon(Icon::Search)
                                .style(ButtonStyle::Dark)
                                .height(44.0)
                                .padding(12.0)
                                .min_width(btn_w)
                                .enabled(!loading)
                                .show(ui)
                                .clicked()
                            {
                                submit_search = true;
                            }
                        });
                        ui.add_space(9.0);

                        // Identificação por áudio.
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if ActionButton::new("Identificar música")
                                .icon(Icon::Waveform)
                                .style(ButtonStyle::Secondary)
                                .compact()
                                .tooltip("Ouve 7 segundos pelo microfone e reconhece a música pela impressão digital do áudio. Depois busca a letra na internet.")
                                .enabled(!self.identify_busy)
                                .show(ui)
                                .clicked()
                            {
                                identify_clicked = true;
                            }
                            if self.identify_busy || self.identify_progress.is_some() {
                                let (elapsed, total) = self.identify_progress.unwrap_or((0.0, IDENTIFY_SECONDS));
                                let txt = format!(
                                    "Ouvindo… {} de {} s",
                                    format_decimal(elapsed, 1),
                                    format_decimal(total, 0)
                                );
                                ui.label(
                                    RichText::new(txt)
                                        .font(font(Weight::MonoMedium, 11.0))
                                        .color(SIGNAL_DARK),
                                );
                            } else {
                                ui.label(
                                    RichText::new("7 s de escuta")
                                        .font(font(Weight::Regular, 11.5))
                                        .color(MUTED),
                                );
                            }
                        });
                        if self.identify_busy || self.identify_progress.is_some() {
                            let (elapsed, total) = self.identify_progress.unwrap_or((0.0, IDENTIFY_SECONDS));
                            let frac = (elapsed / total.max(0.1)).clamp(0.0, 1.0);
                            ui.add_space(5.0);
                            paint_progress_bar(ui, inner_w, frac, SIGNAL);
                        }
                    });

                // Divisória do cabeçalho.
                let (line_rect, _) = ui.allocate_exact_size(Vec2::new(outer_w, 1.0), Sense::hover());
                ui.painter().line_segment(
                    [line_rect.left_center(), line_rect.right_center()],
                    Stroke::new(1.0, LINE_SOFT),
                );

                // -----------------------------------------------------------------
                // Corpo: estados da letra
                // -----------------------------------------------------------------
                let footer_reserve = 28.0;
                let body_h = (ui.available_height() - footer_reserve).max(80.0);

                if self.song.is_some() {
                    // Cabeçalho da música + banner + letra.
                    if let Some(song) = self.song.as_ref() {
                        let meta_pad_x = 18.0;
                        Frame::new()
                            .inner_margin(Margin {
                                left: 18,
                                right: 18,
                                top: 12,
                                bottom: 2,
                            })
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.set_width((outer_w - 36.0).max(80.0));
                                let title_text = theme::truncate(
                                    ui,
                                    &song.title,
                                    font(Weight::Bold, 22.0),
                                    inner_width(outer_w, meta_pad_x),
                                );
                                ui.label(
                                    RichText::new(title_text)
                                        .font(font(Weight::Bold, 22.0))
                                        .color(INK),
                                );
                                let artist_text = theme::truncate(
                                    ui,
                                    &song.artist,
                                    font(Weight::Regular, 13.5),
                                    inner_width(outer_w, meta_pad_x),
                                );
                                ui.label(
                                    RichText::new(artist_text)
                                        .font(font(Weight::Regular, 13.5))
                                        .color(MUTED),
                                );

                                // Outras versões sugeridas pelo lyrics.ovh (títulos diferentes,
                                // para que o chip não seja só um duplicado da faixa atual).
                                let current_title = song.title.to_lowercase();
                                let alternatives: Vec<SongCandidate> = self
                                    .song_candidates
                                    .iter()
                                    .filter(|c| c.title.to_lowercase() != current_title)
                                    .take(2)
                                    .cloned()
                                    .collect();
                                if !alternatives.is_empty() {
                                    ui.add_space(7.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        ui.spacing_mut().item_spacing.y = 6.0;
                                        ui.label(
                                            RichText::new("Outras versões:")
                                                .font(font(Weight::Regular, 11.5))
                                                .color(MUTED),
                                        );
                                        for cand in alternatives.iter() {
                                            let raw_label = if cand
                                                .artist
                                                .eq_ignore_ascii_case(&song.artist)
                                            {
                                                cand.title.clone()
                                            } else {
                                                format!("{} — {}", cand.title, cand.artist)
                                            };
                                            let label = theme::truncate(
                                                ui,
                                                &raw_label,
                                                font(Weight::SemiBold, 11.5),
                                                168.0,
                                            );
                                            let resp = chip(ui, &label, ChipTone::Neutral);
                                            if resp.clicked() {
                                                alt_choice = Some(cand.clone());
                                            }
                                            resp.on_hover_text(format!(
                                                "{} — {}",
                                                cand.artist, cand.title
                                            ));
                                        }
                                    });
                                }
                            });

                        // Banner de estado da cifra.
                        ui.add_space(8.0);
                        Frame::new()
                            .inner_margin(Margin {
                                left: 18,
                                right: 18,
                                top: 0,
                                bottom: 2,
                            })
                            .show(ui, |ui| {
                                let inner_w = inner_width(outer_w, 18.0);
                                let (banner_bg, banner_text) = match song.source {
                                    SongSource::LocalExample => (
                                        SUN_SOFT,
                                        "Exemplo local com cifras fixas sobre a letra.",
                                    ),
                                    SongSource::LyricsOvh => {
                                        if self.timeline.is_empty() {
                                            (
                                                TEAL_SOFT,
                                                "A letra chegou. Toque alguns acordes para desenhar a cifra sobre ela.",
                                            )
                                        } else if self.timeline.is_example() {
                                            (
                                                SUN_SOFT,
                                                "Prévia com o exemplo sintético G · D · Em · C sobre a letra.",
                                            )
                                        } else {
                                            (
                                                TEAL_SOFT,
                                                "Cifra ao vivo: os acordes detectados entram sobre a letra.",
                                            )
                                        }
                                    }
                                };
                                paint_banner(ui, inner_w, banner_bg, banner_text, Icon::Info);
                            })
                            .response
                            .on_hover_text(match song.source {
                                SongSource::LocalExample => "Peixe Vivo é uma cantiga tradicional de domínio público; os acordes são fixos.",
                                SongSource::LyricsOvh => "Os acordes são estimados pelo microfone e distribuídos proporcionalmente sobre a letra. Não há alinhamento exato por palavra.",
                            });
                        ui.add_space(4.0);

                        let scroll_h = (ui.available_height() - footer_reserve - 6.0).max(80.0);
                        let active = self.current_chord;
                        let reset = self.lyrics_scroll_reset;
                        let mut area = ScrollArea::vertical()
                            .id_salt("lyrics_scroll")
                            .auto_shrink([false, false])
                            .max_height(scroll_h)
                            .min_scrolled_height(scroll_h);
                        if reset {
                            area = area.vertical_scroll_offset(0.0);
                        }
                        Frame::new()
                            .inner_margin(Margin {
                                left: 18,
                                right: 16,
                                top: 0,
                                bottom: 0,
                            })
                            .show(ui, |ui| {
                                ui.set_width((outer_w - 34.0).max(80.0));
                                area.show(ui, |ui| {
                                    lyrics_view(ui, song, active);
                                });
                            });
                    }
                } else {
                    // Estados sem letra carregada.
                    match self.search_state.clone() {
                        SearchState::Idle => {
                            let compact_h = (body_h - 2.0).max(80.0);
                            Frame::new()
                                .inner_margin(Margin::symmetric(18, 0))
                                .show(ui, |ui| {
                                    let inner_w = (outer_w - 38.0).max(200.0);
                                    let (rect, _) = ui.allocate_exact_size(
                                        Vec2::new(inner_w, compact_h),
                                        Sense::hover(),
                                    );
                                    let painter = ui.painter().clone();
                                    let center_x = rect.center().x;
                                    let top = rect.top() + 6.0;

                                    // Ilustração autoral: disco + pequena pauta com cifra.
                                    paint_record(&painter, Pos2::new(center_x - 56.0, top + 50.0), 38.0);
                                    let paper_rect = Rect::from_min_max(
                                        Pos2::new(center_x - 6.0, top + 14.0),
                                        Pos2::new(center_x + 100.0, top + 88.0),
                                    );
                                    painter.rect_filled(paper_rect, CornerRadius::same(8), CARD_ALT);
                                    painter.rect_stroke(
                                        paper_rect,
                                        CornerRadius::same(8),
                                        Stroke::new(1.0, LINE),
                                        StrokeKind::Inside,
                                    );
                                    painter.text(
                                        Pos2::new(paper_rect.left() + 11.0, paper_rect.top() + 15.0),
                                        Align2::LEFT_CENTER,
                                        "C      G7",
                                        font(Weight::Bold, 11.5),
                                        SIGNAL_DARK,
                                    );
                                    for (i, w) in [68.0_f32, 52.0, 62.0, 40.0].iter().enumerate() {
                                        let y = paper_rect.top() + 31.0 + i as f32 * 11.0;
                                        painter.line_segment(
                                            [
                                                Pos2::new(paper_rect.left() + 11.0, y),
                                                Pos2::new(paper_rect.left() + 11.0 + w, y),
                                            ],
                                            Stroke::new(2.2, alpha(INK, 55)),
                                        );
                                    }

                                    painter.text(
                                        Pos2::new(center_x, top + 124.0),
                                        Align2::CENTER_CENTER,
                                        "A letra entra na escuta",
                                        font(Weight::Bold, 24.0),
                                        INK,
                                    );
                                    let desc = "Busque a música pelo nome ou deixe o Cifra Viva reconhecê-la pelo som. A letra vem da internet e recebe os acordes que você tocar.";
                                    let mut job = LayoutJob::default();
                                    let text_w = inner_w.min(350.0);
                                    job.wrap.max_width = text_w;
                                    job.append(
                                        desc,
                                        0.0,
                                        TextFormat {
                                            font_id: font(Weight::Regular, 13.5),
                                            color: MUTED,
                                            ..Default::default()
                                        },
                                    );
                                    let galley = layout_job(ui, job);
                                    let desc_w = galley.size().x;
                                    let desc_h = galley.size().y;
                                    painter.galley(
                                        Pos2::new(center_x - desc_w * 0.5, top + 148.0),
                                        galley,
                                        MUTED,
                                    );

                                    // Sugestões clicáveis.
                                    let chips_y = top + 158.0 + desc_h;
                                    let chips = [
                                        ("Legião Urbana · Tempo Perdido", "Legião Urbana Tempo Perdido"),
                                        ("Coldplay · The Scientist", "Coldplay The Scientist"),
                                        ("Chico Buarque · Construção", "Chico Buarque Construção"),
                                    ];
                                    painter.text(
                                        Pos2::new(center_x, chips_y + 4.0),
                                        Align2::CENTER_CENTER,
                                        "Tente com",
                                        font(Weight::MonoMedium, 11.0),
                                        MUTED,
                                    );
                                    let chip_font = font(Weight::SemiBold, 12.5);
                                    let widths: [f32; 3] = std::array::from_fn(|i| {
                                        theme::measure(ui, chips[i].0, chip_font.clone()) + 24.0
                                    });
                                    let gap = 7.0_f32;
                                    let rows: [&[usize]; 2] = [&[0], &[1, 2]];
                                    for (row_i, row) in rows.iter().enumerate() {
                                        let total: f32 = row.iter().map(|&i| widths[i]).sum::<f32>()
                                            + gap * (row.len().saturating_sub(1)) as f32;
                                        let mut cursor = center_x - total * 0.5;
                                        let y = chips_y + 24.0 + row_i as f32 * 38.0;
                                        for &idx in row.iter() {
                                            let (label, query) = chips[idx];
                                            let w = widths[idx];
                                            let chip_rect = Rect::from_min_size(
                                                Pos2::new(cursor, y),
                                                Vec2::new(w, 30.0),
                                            );
                                            let resp = ui.interact(
                                                chip_rect,
                                                ui.id().with(("quick", idx)),
                                                Sense::click(),
                                            );
                                            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                            let bg = if resp.hovered() { CARD_ALT } else { CARD };
                                            painter.rect_filled(chip_rect, CornerRadius::same(15), bg);
                                            painter.rect_stroke(
                                                chip_rect,
                                                CornerRadius::same(15),
                                                Stroke::new(
                                                    1.0,
                                                    if resp.hovered() { INK } else { LINE },
                                                ),
                                                StrokeKind::Inside,
                                            );
                                            painter.text(
                                                chip_rect.center(),
                                                Align2::CENTER_CENTER,
                                                label,
                                                chip_font.clone(),
                                                INK,
                                            );
                                            if resp.clicked() {
                                                quick_query = Some(query.to_string());
                                            }
                                            if resp.has_focus() {
                                                painter.rect_stroke(
                                                    chip_rect.expand(2.5),
                                                    CornerRadius::same(17),
                                                    Stroke::new(2.0, SIGNAL),
                                                    StrokeKind::Outside,
                                                );
                                            }
                                            cursor += w + gap;
                                        }
                                    }

                                    // Exemplo local.
                                    let example_y = chips_y + 24.0 + 38.0 + 38.0;
                                    if example_y + 44.0 < rect.bottom() {
                                        let btn_w = 214.0;
                                        let btn_rect = Rect::from_min_size(
                                            Pos2::new(center_x - btn_w * 0.5, example_y),
                                            Vec2::new(btn_w, 36.0),
                                        );
                                        ui.scope_builder(
                                            UiBuilder::new()
                                                .max_rect(btn_rect)
                                                .layout(Layout::left_to_right(Align::Center)),
                                            |ui| {
                                                if ActionButton::new("Ouvir exemplo: Peixe Vivo")
                                                    .icon(Icon::Music)
                                                    .style(ButtonStyle::Secondary)
                                                    .height(36.0)
                                                    .padding(15.0)
                                                    .tooltip("Abre uma cantiga tradicional de domínio público com cifras fixas, sem precisar de internet.")
                                                    .show(ui)
                                                    .clicked()
                                                {
                                                    example_clicked = true;
                                                }
                                            },
                                        );
                                    }
                                });
                        }
                        SearchState::Loading => {
                            Frame::new()
                                .inner_margin(Margin::symmetric(18, 0))
                                .show(ui, |ui| {
                                    let inner_w = (outer_w - 38.0).max(200.0);
                                    let (rect, _) = ui.allocate_exact_size(
                                        Vec2::new(inner_w, (body_h - 2.0).max(80.0)),
                                        Sense::hover(),
                                    );
                                    paint_loading_state(ui, rect, &self.search_query, &self.identified_track);
                                });
                        }
                        SearchState::Error { title, detail, can_retry } => {
                            Frame::new()
                                .inner_margin(Margin::symmetric(18, 0))
                                .show(ui, |ui| {
                                    let inner_w = (outer_w - 38.0).max(200.0);
                                    let (rect, _) = ui.allocate_exact_size(
                                        Vec2::new(inner_w, (body_h - 2.0).max(80.0)),
                                        Sense::hover(),
                                    );
                                    let clicked = paint_error_state(ui, rect, &title, &detail, can_retry);
                                    if clicked {
                                        retry_clicked = true;
                                    }
                                });
                        }
                        SearchState::Loaded => {}
                    }
                }

                // Rodapé de atribuição.
                if self.song.is_some() || matches!(self.search_state, SearchState::Loaded) {
                    let text = match self.song.as_ref().map(|s| &s.source) {
                        Some(SongSource::LocalExample) => {
                            "Exemplo local · domínio público · cifras fixas"
                        }
                        Some(SongSource::LyricsOvh) => {
                            "Letra: lyrics.ovh · acordes: detecção local"
                        }
                        None => "",
                    };
                    let (footer_rect, _) =
                        ui.allocate_exact_size(Vec2::new(outer_w, footer_reserve), Sense::hover());
                    let painter = ui.painter();
                    let y = footer_rect.center().y + 2.0;
                    painter.line_segment(
                        [
                            Pos2::new(footer_rect.left() + 18.0, footer_rect.top() + 1.0),
                            Pos2::new(footer_rect.right() - 18.0, footer_rect.top() + 1.0),
                        ],
                        Stroke::new(1.0, LINE_SOFT),
                    );
                    let icon_rect = Rect::from_center_size(
                        Pos2::new(footer_rect.left() + 27.0, y),
                        Vec2::splat(13.0),
                    );
                    paint_icon(painter, Icon::Info, icon_rect, MUTED, 1.7);
                    painter.text(
                        Pos2::new(footer_rect.left() + 39.0, y),
                        Align2::LEFT_CENTER,
                        text,
                        font(Weight::Mono, 10.5),
                        MUTED,
                    );
                }
            });

        // Ações adiadas.
        if submit_search {
            let query = self.search_query.clone();
            self.start_search(query, &ctx);
        }
        if identify_clicked {
            self.start_identify(&ctx);
        }
        if close_clicked {
            self.close_song();
        }
        if retry_clicked {
            self.retry_last_search(&ctx);
        }
        if example_clicked {
            self.load_example_song();
        }
        if let Some(query) = quick_query {
            self.search_query = query.clone();
            self.start_search(query, &ctx);
        }
        if let Some(cand) = alt_choice {
            self.start_track_lookup(cand.artist, cand.title, false, &ctx);
        }
        if self.lyrics_scroll_reset && self.song.is_some() {
            self.lyrics_scroll_reset = false;
        }
    }

    fn render_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.toast.as_ref() else {
            return;
        };
        let elapsed = toast.created.elapsed().as_secs_f32();
        let ttl = toast.ttl.as_secs_f32();
        let fade_in = (elapsed / 0.18).clamp(0.0, 1.0);
        let fade_out = ((ttl - elapsed) / 0.35).clamp(0.0, 1.0);
        let opacity = fade_in.min(fade_out).clamp(0.0, 1.0);
        if opacity <= 0.01 {
            ctx.request_repaint_after(Duration::from_millis(30));
            return;
        }
        let (icon, accent) = match toast.kind {
            ToastKind::Success => (Icon::Check, SUN),
            ToastKind::Info => (Icon::Info, SUN),
            ToastKind::Error => (Icon::Alert, SIGNAL),
        };
        let font_id = font(Weight::Medium, 13.5);
        let max_w = 560.0_f32.min(ctx.screen_rect().width() - 80.0);
        let mut job = LayoutJob::default();
        job.wrap.max_width = max_w - 76.0;
        job.append(
            &toast.message,
            0.0,
            TextFormat {
                font_id: font_id.clone(),
                color: alpha(WHITE, (opacity * 255.0) as u8),
                ..Default::default()
            },
        );
        let galley = ctx.fonts(|f| f.layout_job(job));
        let content_w = galley.size().x + 76.0;
        let content_h = galley.size().y.max(22.0) + 24.0;
        egui::Area::new(Id::new("cifra_viva_toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, [0.0, -22.0])
            .interactable(false)
            .show(ctx, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(content_w, content_h), Sense::hover());
                let painter = ui.painter();
                let bg = alpha(INK, (opacity * 244.0) as u8);
                painter.rect_filled(
                    rect.translate(Vec2::new(0.0, 3.0)),
                    CornerRadius::same(13),
                    alpha(Color32::BLACK, (opacity * 45.0) as u8),
                );
                painter.rect_filled(rect, CornerRadius::same(13), bg);
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(13),
                    Stroke::new(1.0, alpha(WHITE, (opacity * 26.0) as u8)),
                    StrokeKind::Inside,
                );
                let icon_rect = Rect::from_center_size(
                    Pos2::new(rect.left() + 27.0, rect.center().y),
                    Vec2::splat(18.0),
                );
                paint_icon(
                    painter,
                    icon,
                    icon_rect,
                    alpha(accent, (opacity * 255.0) as u8),
                    2.0,
                );
                painter.galley(
                    Pos2::new(rect.left() + 48.0, rect.center().y - galley.size().y * 0.5),
                    galley,
                    alpha(WHITE, (opacity * 255.0) as u8),
                );
            });
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

impl eframe::App for CifraVivaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_search();
        self.poll_devices();
        self.poll_audio_start(ctx);
        self.poll_audio(ctx);
        self.animate(ctx);
        self.handle_screenshot(ctx);
        self.render(ctx);

        let busy = self.listening
            || self.audio_starting
            || self.search_rx.is_some()
            || self.identify_busy
            || self.toast.is_some()
            || self.screenshot_path.is_some();
        let chroma_moving =
            (0..12).any(|i| (self.chroma_target[i] - self.chroma_display[i]).abs() > 0.002);
        if busy || chroma_moving {
            ctx.request_repaint_after(Duration::from_millis(if self.listening { 16 } else { 33 }));
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [
            PAPER.r() as f32 / 255.0,
            PAPER.g() as f32 / 255.0,
            PAPER.b() as f32 / 255.0,
            1.0,
        ]
    }
}

// ---------------------------------------------------------------------------
// Funções de pintura auxiliares
// ---------------------------------------------------------------------------

fn format_decimal(value: f32, decimals: usize) -> String {
    let raw = format!("{value:.decimals$}");
    raw.replace('.', ",")
}

fn inner_width(outer_w: f32, pad_x: f32) -> f32 {
    (outer_w - 2.0 * pad_x - 2.0).max(80.0)
}

fn paint_brand(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 42.0), Sense::hover());
    let painter = ui.painter();
    let logo_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - 18.0),
        Vec2::splat(36.0),
    );
    paint_logo(painter, logo_rect);
    painter.text(
        Pos2::new(logo_rect.right() + 11.0, rect.center().y - 8.0),
        Align2::LEFT_CENTER,
        "Cifra Viva",
        font(Weight::Display, 24.0),
        WHITE,
    );
    paint_tracked(
        painter,
        Pos2::new(logo_rect.right() + 12.0, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        "cifra de ouvido",
        font(Weight::Mono, 10.0),
        alpha(WHITE, 185),
        0.15,
    );
}

fn paint_status_pill(ui: &mut Ui, listening: bool, starting: bool, time: f64) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(96.0, 36.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), PETROL_SOFT);
    painter.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(1.0, PETROL_LINE),
        StrokeKind::Inside,
    );
    let center = Pos2::new(rect.left() + 17.0, rect.center().y);
    let pulse = ((time * 2.4).sin() * 0.5 + 0.5) as f32;
    let (dot, label, text_color) = if starting {
        (SUN, "Abrindo", WHITE)
    } else if listening {
        (SIGNAL, "No ar", WHITE)
    } else {
        (MUTED_DARK, "Em espera", MUTED_DARK)
    };
    if starting || listening {
        let halo = if starting {
            0.35 + 0.35 * (time * 4.0).sin().abs() as f32
        } else {
            0.35 + 0.65 * pulse
        };
        draw_status_dot(painter, center, dot, halo, 62);
    } else {
        draw_status_dot(painter, center, dot, 0.0, 0);
    }
    painter.text(
        Pos2::new(rect.left() + 29.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font(Weight::Medium, 12.5),
        text_color,
    );
}

fn popup_menu_style(ctx: &egui::Context) -> StyleModifier {
    let mut base = (*ctx.style()).clone();
    let mut visuals = base.visuals.clone();
    visuals.window_fill = CARD;
    visuals.panel_fill = CARD;
    visuals.window_stroke = Stroke::new(1.0, LINE);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.widgets.inactive.weak_bg_fill = CARD;
    visuals.widgets.inactive.bg_fill = CARD;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.2, INK);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE_SOFT);
    visuals.widgets.hovered.weak_bg_fill = CARD_ALT;
    visuals.widgets.hovered.bg_fill = CARD_ALT;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, INK);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.active.weak_bg_fill = SUN_SOFT;
    visuals.widgets.active.bg_fill = SUN_SOFT;
    visuals.widgets.active.fg_stroke = Stroke::new(1.2, INK);
    visuals.selection.bg_fill = SUN_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, INK);
    visuals.override_text_color = Some(INK);
    base.visuals = visuals;
    StyleModifier::from(move |style: &mut Style| {
        *style = base.clone();
    })
}

fn paint_tag(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) {
    let job = tracked_job(text, font(Weight::MonoMedium, 9.5), fg, 0.8);
    let galley = layout_job(ui, job);
    let size = Vec2::new(galley.size().x + 20.0, 21.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);
}

fn paint_wrapped(
    painter: &egui::Painter,
    pos: Pos2,
    max_width: f32,
    text: &str,
    font_id: FontId,
    color: Color32,
) -> Vec2 {
    let mut job = LayoutJob::default();
    job.wrap.max_width = max_width.max(40.0);
    job.append(
        text,
        0.0,
        TextFormat {
            font_id,
            color,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    let size = galley.size();
    painter.galley(pos, galley, color);
    size
}

fn render_error_banner(ui: &mut Ui, width: f32, message: &str) -> (f32, bool) {
    let font_id = font(Weight::Medium, 13.0);
    let text_w = (width - 76.0).max(100.0);
    let mut job = LayoutJob::default();
    job.wrap.max_width = text_w;
    job.append(
        message,
        0.0,
        TextFormat {
            font_id,
            color: INK,
            ..Default::default()
        },
    );
    let galley = layout_job(ui, job);
    let height = galley.size().y + 20.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), SIGNAL_SOFT);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, alpha(SIGNAL, 130)),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 22.0, rect.center().y),
        Vec2::splat(18.0),
    );
    paint_icon(painter, Icon::Alert, icon_rect, DANGER, 2.0);
    painter.galley(
        Pos2::new(rect.left() + 40.0, rect.center().y - galley.size().y * 0.5),
        galley,
        INK,
    );
    // Botão de fechar desenhado à parte, com interação.
    let close_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 22.0, rect.center().y),
        Vec2::splat(26.0),
    );
    let resp = ui.interact(
        close_rect,
        ui.id().with("dismiss_audio_error"),
        Sense::click(),
    );
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if resp.hovered() {
        ui.painter()
            .circle_filled(close_rect.center(), 13.0, alpha(WHITE, 120));
    }
    paint_icon(ui.painter(), Icon::Close, close_rect.shrink(6.0), INK, 2.0);
    if resp.clicked() {
        (0.0, true)
    } else {
        // Inclui o espaço de 10 px que separa o banner das colunas.
        ui.add_space(10.0);
        (height + 10.0, false)
    }
}

fn paint_progress_bar(ui: &mut Ui, width: f32, frac: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), INK_WELL);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.01 {
        let fill = Rect::from_min_max(
            rect.min,
            Pos2::new(rect.left() + rect.width() * f, rect.bottom()),
        );
        painter.rect_filled(fill, CornerRadius::same(3), color);
    }
}

fn paint_banner(ui: &mut Ui, width: f32, bg: Color32, text: &str, icon: Icon) -> f32 {
    let font_id = font(Weight::Medium, 12.5);
    let mut job = LayoutJob::default();
    job.wrap.max_width = (width - 44.0).max(80.0);
    job.append(
        text,
        0.0,
        TextFormat {
            font_id,
            color: INK,
            ..Default::default()
        },
    );
    let galley = layout_job(ui, job);
    let h = galley.size().y + 16.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(9), bg);
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 18.0, rect.center().y),
        Vec2::splat(15.0),
    );
    paint_icon(painter, icon, icon_rect, TEAL_DARK, 1.8);
    painter.galley(
        Pos2::new(rect.left() + 32.0, rect.center().y - galley.size().y * 0.5),
        galley,
        INK,
    );
    h
}

fn paint_loading_state(ui: &mut Ui, rect: Rect, query: &str, identified: &Option<RecognizedTrack>) {
    let painter = ui.painter().clone();
    let center_x = rect.center().x;
    let top = rect.top() + 16.0;
    let time = ui.input(|i| i.time) as f32;

    // Disco girando devagar com arco tangerina.
    let disc_center = Pos2::new(center_x, top + 46.0);
    paint_record(&painter, disc_center, 36.0);
    let angle = time * 1.8;
    let dir = Vec2::new(angle.cos(), angle.sin());
    painter.line_segment(
        [disc_center + dir * 20.0, disc_center + dir * 38.0],
        Stroke::new(3.0, SIGNAL),
    );
    painter.circle_filled(disc_center, 5.0, SUN);

    let title = if identified.is_some() {
        "Buscando a letra da música reconhecida…"
    } else {
        "Procurando a letra…"
    };
    painter.text(
        Pos2::new(center_x, top + 104.0),
        Align2::CENTER_CENTER,
        title,
        font(Weight::Bold, 19.0),
        INK,
    );
    let subtitle = if let Some(track) = identified {
        format!("{} — {}", track.artist, track.title)
    } else {
        format!("“{query}”")
    };
    let sub = theme::truncate(
        ui,
        &subtitle,
        font(Weight::Regular, 13.5),
        rect.width() - 20.0,
    );
    painter.text(
        Pos2::new(center_x, top + 128.0),
        Align2::CENTER_CENTER,
        sub,
        font(Weight::Regular, 13.5),
        MUTED,
    );

    // Linhas esqueleto com pulsação suave.
    let pulse = 0.55 + 0.25 * (time * 2.6).sin();
    let skeleton_w = rect.width().min(330.0);
    let sk_left = center_x - skeleton_w * 0.5;
    for (i, frac) in [0.86_f32, 0.70, 0.78, 0.56, 0.82, 0.48].iter().enumerate() {
        let y = top + 158.0 + i as f32 * 22.0;
        let bar = Rect::from_min_size(Pos2::new(sk_left, y), Vec2::new(skeleton_w * frac, 10.0));
        painter.rect_filled(
            bar,
            CornerRadius::same(5),
            alpha(PAPER_DEEP, (pulse * 255.0) as u8),
        );
    }
    ui.ctx().request_repaint_after(Duration::from_millis(50));
}

fn paint_error_state(ui: &mut Ui, rect: Rect, title: &str, detail: &str, can_retry: bool) -> bool {
    let painter = ui.painter().clone();
    let center_x = rect.center().x;
    let top = rect.top() + 22.0;
    let icon_center = Pos2::new(center_x, top + 26.0);
    painter.circle_filled(icon_center, 26.0, SIGNAL_SOFT);
    let icon_rect = Rect::from_center_size(icon_center, Vec2::splat(24.0));
    paint_icon(&painter, Icon::Alert, icon_rect, SIGNAL_DARK, 2.0);

    painter.text(
        Pos2::new(center_x, top + 72.0),
        Align2::CENTER_CENTER,
        title,
        font(Weight::Bold, 21.0),
        INK,
    );

    let max_w = rect.width().min(340.0);
    let mut job = LayoutJob::default();
    job.wrap.max_width = max_w;
    job.append(
        detail,
        0.0,
        TextFormat {
            font_id: font(Weight::Regular, 13.5),
            color: MUTED,
            ..Default::default()
        },
    );
    let galley = layout_job(ui, job);
    let desc_w = galley.size().x;
    let desc_h = galley.size().y;
    painter.galley(
        Pos2::new(center_x - desc_w * 0.5, top + 92.0),
        galley,
        MUTED,
    );

    let mut clicked = false;
    if can_retry {
        let btn_rect = Rect::from_center_size(
            Pos2::new(center_x, top + 100.0 + desc_h + 24.0),
            Vec2::new(178.0, 36.0),
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(btn_rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                if ActionButton::new("Tentar de novo")
                    .icon(Icon::Refresh)
                    .style(ButtonStyle::Secondary)
                    .height(36.0)
                    .padding(15.0)
                    .show(ui)
                    .clicked()
                {
                    clicked = true;
                }
            },
        );
    }
    ui.ctx().request_repaint_after(Duration::from_millis(50));
    clicked
}
