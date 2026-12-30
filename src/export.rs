//! Exportação em texto: tablatura, cifra na letra e arquivo para Downloads.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::lyrics::SongSheet;
use crate::music::tab::{make_columns, render_tab_text};
use crate::timeline::Timeline;

/// Monta o texto completo de exportação (tablatura + cifra na letra, se houver).
pub fn build_export(sheet: Option<&SongSheet>, timeline: &Timeline) -> String {
    let mut out = String::new();
    out.push_str("CIFRA VIVA\n");
    out.push_str("==========\n\n");

    match sheet {
        Some(song) => {
            out.push_str(&format!("Música: {} — {}\n", song.title, song.artist));
            out.push_str(&format!("Fonte da letra: {}\n", song.source.label()));
            if !song.has_chords() {
                out.push_str("Cifra: toque alguns acordes no microfone para preencher os acordes sobre a letra.\n");
            }
            out.push_str("\nCIFRA NA LETRA\n--------------\n\n");
            out.push_str(&song.lyrics_with_chords_plain());
            out.push_str("\n\n");
        }
        None => {
            out.push_str("Música: (nenhuma letra carregada)\n\n");
        }
    }

    out.push_str("TABLATURA\n---------\n");
    out.push_str("Afinação padrão: E A D G B E (6ª para 1ª corda)\n");
    out.push_str(&format!("Sequência: {}\n", timeline.sequence_label()));
    if timeline.is_example() {
        out.push_str("Origem: exemplo sintético de demonstração\n");
    }
    out.push('\n');

    if timeline.is_empty() {
        out.push_str("Nenhum acorde registrado ainda.\n");
    } else {
        let cols = make_columns(&timeline.chords());
        out.push_str(&render_tab_text(&cols, 4));
    }

    out.push_str(
        "\nObservação: a detecção de notas e acordes é uma estimativa automática.\n\
         Confira de ouvido antes de tocar. Gerado pelo Cifra Viva.\n",
    );
    out
}

/// Nome de arquivo com data/hora UTC: cifra-viva-AAAAMMDD-HHMMSS.txt.
pub fn timestamp_filename(unix_seconds: u64) -> String {
    let days = (unix_seconds / 86_400) as i64;
    let secs_of_day = unix_seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    format!("cifra-viva-{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}.txt")
}

/// Algoritmo civil_from_days de Howard Hinnant (dias desde 1970-01-01).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Grava o texto em `dir` com nome único e retorna o caminho criado.
pub fn write_export_in_dir(dir: &Path, contents: &str, now: SystemTime) -> Result<PathBuf, String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
    let unix = now
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let base = timestamp_filename(unix);
    let stem = base.trim_end_matches(".txt").to_string();
    let mut path = dir.join(&base);
    let mut suffix = 2;
    while path.exists() {
        path = dir.join(format!("{stem}-{suffix}.txt"));
        suffix += 1;
    }
    fs::write(&path, contents)
        .map_err(|e| format!("Não foi possível salvar {}: {e}", path.display()))?;
    Ok(path)
}

/// Salva em ~/Downloads (ou na pasta atual se HOME não existir).
pub fn write_export_to_downloads(contents: &str) -> Result<PathBuf, String> {
    let dir = std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Downloads"))
        .unwrap_or_else(|| PathBuf::from("."));
    write_export_in_dir(&dir, contents, SystemTime::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn formats_timestamp_in_utc() {
        assert_eq!(timestamp_filename(0), "cifra-viva-19700101-000000.txt");
        // 2026-12-29 20:15:30 UTC
        let secs = 1_798_575_330;
        assert_eq!(timestamp_filename(secs), "cifra-viva-20261229-201530.txt");
    }

    #[test]
    fn export_contains_song_tab_and_disclaimer() {
        let sheet = SongSheet::example_peixe_vivo();
        let timeline = Timeline::example();
        let text = build_export(Some(&sheet), &timeline);
        assert!(text.contains("Música: Peixe Vivo — Domínio público · tradição oral"));
        assert!(text.contains("CIFRA NA LETRA"));
        assert!(text.contains("C     G7\nPeixe vivo"));
        assert!(text.contains("TABLATURA"));
        assert!(text.contains("Sequência: G · D · Em · C"));
        assert!(text.contains("e|--3---|--2---|--0---|--0---|"));
        assert!(text.contains("estimativa automática"));
    }

    #[test]
    fn export_handles_empty_timeline() {
        let text = build_export(None, &Timeline::new());
        assert!(text.contains("Nenhum acorde registrado ainda."));
        assert!(!text.contains("e|"));
    }

    #[test]
    fn writes_unique_files() {
        let dir =
            std::env::temp_dir().join(format!("cifra-viva-export-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let at = UNIX_EPOCH + Duration::from_secs(1_798_575_330);
        let p1 = write_export_in_dir(&dir, "um", at).unwrap();
        let p2 = write_export_in_dir(&dir, "dois", at).unwrap();
        assert_ne!(p1, p2);
        assert_eq!(fs::read_to_string(&p1).unwrap(), "um");
        assert_eq!(fs::read_to_string(&p2).unwrap(), "dois");
        assert!(p1.file_name().unwrap().to_string_lossy().ends_with(".txt"));
        let _ = fs::remove_dir_all(&dir);
    }
}
