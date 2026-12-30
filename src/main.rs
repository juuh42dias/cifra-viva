//! Cifra Viva — aplicativo nativo para macOS.

use std::path::PathBuf;
use std::sync::Arc;

use cifra_viva::app::{AppOptions, CifraVivaApp, DemoMode};

fn load_icon() -> Option<eframe::egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .ok()?
        .to_rgba8();
    Some(eframe::egui::IconData {
        rgba: image.as_raw().clone(),
        width: image.width(),
        height: image.height(),
    })
}

fn print_help() {
    println!(
        "Cifra Viva — cifra de ouvido\n\n\
         Uso:\n  cifra-viva [--demo <live|empty|loading|error|identify>] [--screenshot <arquivo.png>] [--size <LARGURAxALTURA>]\n\n\
         Opções de desenvolvimento:\n  \
         --demo <modo>            abre com um estado de demonstração: live, empty, loading, error, identify ou online\n  \
         --screenshot <arquivo>   salva uma captura da janela e encerra\n  \
         --size <LxAxA>           tamanho inicial da janela, ex.: 1400x900\n  \
         -h, --help               mostra esta ajuda"
    );
}

fn parse_size(raw: &str) -> Option<(f32, f32)> {
    let lower = raw.to_lowercase();
    let (w, h) = lower.split_once('x')?;
    let w: f32 = w.trim().parse().ok()?;
    let h: f32 = h.trim().parse().ok()?;
    if (960.0..=3200.0).contains(&w) && (640.0..=2200.0).contains(&h) {
        Some((w, h))
    } else {
        None
    }
}

fn main() -> eframe::Result<()> {
    let mut demo = DemoMode::None;
    let mut screenshot: Option<PathBuf> = None;
    let mut size = (1400.0_f32, 900.0_f32);

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--demo" => match args.next().as_deref() {
                Some("live") => demo = DemoMode::Live,
                Some("empty") => demo = DemoMode::Empty,
                Some("loading") => demo = DemoMode::Loading,
                Some("error") => demo = DemoMode::Error,
                Some("identify") => demo = DemoMode::Identify,
                Some("online") => demo = DemoMode::Online,
                Some(other) => {
                    eprintln!("modo de demonstração desconhecido: {other}");
                    std::process::exit(2);
                }
                None => demo = DemoMode::Live,
            },
            "--screenshot" => match args.next() {
                Some(path) => screenshot = Some(PathBuf::from(path)),
                None => {
                    eprintln!("--screenshot exige o caminho do arquivo PNG");
                    std::process::exit(2);
                }
            },
            "--size" => match args.next().as_deref().and_then(parse_size) {
                Some(s) => size = s,
                None => {
                    eprintln!("--size espera algo como 1400x900 (largura entre 960 e 3200)");
                    std::process::exit(2);
                }
            },
            other => {
                eprintln!("opção desconhecida: {other} (use --help)");
                std::process::exit(2);
            }
        }
    }

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Cifra Viva")
        .with_app_id("dev.juliana.cifraviva")
        .with_inner_size([size.0, size.1])
        .with_min_inner_size([1180.0, 760.0]);
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        centered: true,
        vsync: true,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let app_options = AppOptions { demo, screenshot };

    eframe::run_native(
        "Cifra Viva",
        native_options,
        Box::new(move |cc| {
            cifra_viva::theme::setup_fonts(&cc.egui_ctx);
            cifra_viva::theme::apply_style(&cc.egui_ctx);
            Ok(Box::new(CifraVivaApp::new(cc, app_options)))
        }),
    )
}
