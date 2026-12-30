//! Letras online (lyrics.ovh) e cifras sobre a letra.
//!
//! As letras vêm da API pública lyrics.ovh. Os acordes sobre a letra são os
//! detectados localmente, distribuídos de forma proporcional ao texto; o
//! exemplo local "Peixe Vivo" tem posições de acorde autorais.

use std::time::Duration;

use serde_json::Value;

use crate::music::chord::Chord;

const USER_AGENT: &str = "CifraViva/0.1 (+https://github.com/juuh42dias/cifra-viva)";
const SUGGEST_URL: &str = "https://api.lyrics.ovh/suggest/";
const LYRICS_URL: &str = "https://api.lyrics.ovh/v1/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongCandidate {
    pub artist: String,
    pub title: String,
}

impl SongCandidate {
    pub fn display(&self) -> String {
        format!("{} — {}", self.artist, self.title)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongSource {
    LocalExample,
    LyricsOvh,
}

impl SongSource {
    pub fn label(&self) -> &'static str {
        match self {
            SongSource::LocalExample => "Exemplo local",
            SongSource::LyricsOvh => "Letra via lyrics.ovh",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordPlacement {
    /// Índice da palavra (0-based) em que o acorde começa.
    pub word: usize,
    pub chord: Chord,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LyricLine {
    pub text: String,
    pub chords: Vec<ChordPlacement>,
}

impl LyricLine {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            chords: Vec::new(),
        }
    }

    pub fn words(&self) -> Vec<&str> {
        self.text.split_whitespace().collect()
    }
}

#[derive(Clone, Debug)]
pub struct SongSheet {
    pub title: String,
    pub artist: String,
    pub lines: Vec<LyricLine>,
    /// Letra sem acordes; base para redistribuir os acordes detectados.
    base_lines: Vec<LyricLine>,
    /// Quando true, os acordes são fixos (exemplo local) e não são sobrescritos.
    authored: bool,
    pub source: SongSource,
}

impl SongSheet {
    /// Cria uma cifra a partir de texto puro; linhas em branco viram separadores.
    pub fn from_online(title: &str, artist: &str, raw_lyrics: &str) -> Option<Self> {
        let lines = parse_plain_lyrics(raw_lyrics);
        if lines.is_empty() {
            return None;
        }
        Some(Self {
            title: clean_meta(title),
            artist: clean_meta(artist),
            base_lines: lines.clone(),
            lines,
            authored: false,
            source: SongSource::LyricsOvh,
        })
    }

    /// Exemplo local de domínio público com acordes fixos sobre a letra.
    pub fn example_peixe_vivo() -> Self {
        const LINES: &[(&str, &[(usize, &str)])] = &[
            ("Peixe vivo", &[(0, "C"), (1, "G7")]),
            ("Como poderei viver", &[(0, "C"), (1, "F"), (2, "C")]),
            ("Como poderei viver", &[(0, "C"), (1, "F"), (2, "C")]),
            ("Sem a tua, sem a tua", &[(0, "G7"), (3, "C")]),
            ("Sem a tua companhia", &[(0, "G7"), (3, "C")]),
            ("Sem a tua, sem a tua", &[(0, "G7"), (3, "C")]),
            ("Sem a tua companhia", &[(0, "G7"), (3, "C")]),
            ("", &[]),
            ("Os pastores desta aldeia", &[(0, "C"), (2, "G7")]),
            ("Já me fazem zombaria", &[(0, "C"), (1, "F"), (3, "C")]),
            (
                "Por me verem assim chorando",
                &[(0, "C"), (2, "F"), (4, "C")],
            ),
            ("Sem a tua, sem a tua", &[(0, "G7"), (3, "C")]),
            ("Sem a tua companhia", &[(0, "G7"), (3, "C")]),
            ("Sem a tua, sem a tua", &[(0, "G7"), (3, "C")]),
            ("Sem a tua companhia", &[(0, "G7"), (3, "C")]),
        ];
        let lines: Vec<LyricLine> = LINES
            .iter()
            .map(|(text, chords)| LyricLine {
                text: text.to_string(),
                chords: chords
                    .iter()
                    .filter_map(|(word, symbol)| {
                        Chord::from_symbol(symbol)
                            .map(|chord| ChordPlacement { word: *word, chord })
                    })
                    .collect(),
            })
            .collect();
        Self {
            title: "Peixe Vivo".to_string(),
            artist: "Domínio público · tradição oral".to_string(),
            base_lines: lines.clone(),
            lines,
            authored: true,
            source: SongSource::LocalExample,
        }
    }

    pub fn is_authored(&self) -> bool {
        self.authored
    }

    /// Distribui os acordes detectados sobre a letra (apenas para letras online).
    ///
    /// Com mais linhas do que acordes, cada acorde ocupa o início de uma linha,
    /// espaçados do primeiro ao último verso. Com mais acordes do que linhas,
    /// eles se espalham por todas as palavras da letra. É uma aproximação
    /// visual deliberada: o app não faz reconhecimento de fala nem alinhamento
    /// forçado de letra.
    pub fn set_detected_chords(&mut self, chords: &[Chord]) {
        if self.authored {
            return;
        }
        let mut lines = self.base_lines.clone();
        distribute_chords(&mut lines, chords);
        self.lines = lines;
    }

    pub fn has_chords(&self) -> bool {
        self.lines.iter().any(|l| !l.chords.is_empty())
    }

    pub fn chord_count(&self) -> usize {
        self.lines.iter().map(|l| l.chords.len()).sum()
    }

    pub fn plain_lyrics(&self) -> String {
        self.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Letra com acordes em texto puro, com os acordes alinhados sobre as palavras.
    pub fn lyrics_with_chords_plain(&self) -> String {
        let mut out = Vec::new();
        for line in &self.lines {
            if line.text.trim().is_empty() {
                out.push(String::new());
                continue;
            }
            if line.chords.is_empty() {
                out.push(line.text.clone());
                continue;
            }
            let words: Vec<&str> = line.words();
            let word_starts: Vec<usize> = {
                let mut starts = Vec::with_capacity(words.len());
                let mut offset = 0usize;
                for w in &words {
                    starts.push(offset);
                    offset += w.chars().count() + 1;
                }
                starts
            };
            let line_len = line.text.chars().count();
            let mut chord_row: Vec<char> = vec![' '; line_len.max(1)];
            let mut placements: Vec<&ChordPlacement> = line.chords.iter().collect();
            placements.sort_by_key(|p| p.word);
            for p in placements {
                let word = p.word.min(words.len().saturating_sub(1));
                let mut pos = word_starts.get(word).copied().unwrap_or(0);
                // Evita colisão entre acordes na mesma palavra ou em palavras vizinhas.
                while pos < chord_row.len() && chord_row[pos] != ' ' {
                    pos += 1;
                }
                let sym: Vec<char> = p.chord.symbol().chars().collect();
                if chord_row.len() < pos + sym.len() {
                    chord_row.resize(pos + sym.len(), ' ');
                }
                for (i, ch) in sym.iter().enumerate() {
                    chord_row[pos + i] = *ch;
                }
            }
            let chord_line: String = chord_row.iter().collect();
            out.push(chord_line.trim_end().to_string());
            out.push(line.text.clone());
        }
        out.join("\n")
    }
}

fn clean_meta(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_plain_lyrics(raw: &str) -> Vec<LyricLine> {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines: Vec<LyricLine> = normalized
        .split('\n')
        .map(|l| LyricLine::plain(l.trim_end().to_string()))
        .collect();
    // Remove linhas vazias nas pontas.
    while lines.first().is_some_and(|l| l.text.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.text.trim().is_empty()) {
        lines.pop();
    }
    // Colapsa mais de uma linha vazia consecutiva.
    let mut collapsed: Vec<LyricLine> = Vec::with_capacity(lines.len());
    for line in lines {
        if line.text.trim().is_empty() && collapsed.last().is_some_and(|l| l.text.is_empty()) {
            continue;
        }
        collapsed.push(line);
    }
    collapsed
}

/// Distribui acordes sobre linhas de letra. Exposto para testes.
pub fn distribute_chords(lines: &mut [LyricLine], chords: &[Chord]) {
    for line in lines.iter_mut() {
        line.chords.clear();
    }
    if chords.is_empty() || lines.is_empty() {
        return;
    }
    let content: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.words().is_empty())
        .map(|(i, _)| i)
        .collect();
    if content.is_empty() {
        return;
    }
    let line_count = content.len();
    let chord_count = chords.len();

    if chord_count == 1 {
        lines[content[0]].chords.push(ChordPlacement {
            word: 0,
            chord: chords[0],
        });
        return;
    }

    if chord_count <= line_count {
        for (j, chord) in chords.iter().enumerate() {
            let line_pos = j * (line_count - 1) / (chord_count - 1);
            let target = content[line_pos];
            lines[target].chords.push(ChordPlacement {
                word: 0,
                chord: *chord,
            });
        }
    } else {
        let total_words: usize = content
            .iter()
            .map(|i| lines[*i].words().len())
            .sum::<usize>()
            .max(1);
        for (j, chord) in chords.iter().enumerate() {
            let mut remaining = j * (total_words - 1) / (chord_count - 1);
            for &line_idx in &content {
                let n = lines[line_idx].words().len().max(1);
                if remaining < n {
                    lines[line_idx].chords.push(ChordPlacement {
                        word: remaining,
                        chord: *chord,
                    });
                    break;
                }
                remaining -= n;
            }
        }
    }

    for line in lines.iter_mut() {
        line.chords.sort_by_key(|p| p.word);
    }
}

// ---------------------------------------------------------------------------
// Busca online
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum LyricsError {
    EmptyQuery,
    NotFound,
    NoLyrics(Vec<SongCandidate>),
    Network(String),
}

impl LyricsError {
    pub fn title(&self) -> &'static str {
        match self {
            LyricsError::EmptyQuery => "Digite o nome de uma música",
            LyricsError::NotFound => "Nenhuma música encontrada",
            LyricsError::NoLyrics(_) => "Letra não disponível",
            LyricsError::Network(_) => "Não foi possível acessar a internet",
        }
    }

    pub fn detail(&self) -> String {
        match self {
            LyricsError::EmptyQuery => {
                "Escreva o artista e o título, por exemplo: Legião Urbana Tempo Perdido.".to_string()
            }
            LyricsError::NotFound => {
                "Confira a grafia ou tente apenas o título da música. Você também pode colar menos palavras na busca.".to_string()
            }
            LyricsError::NoLyrics(candidates) => {
                let names = candidates
                    .iter()
                    .take(3)
                    .map(|c| c.display())
                    .collect::<Vec<_>>()
                    .join("; ");
                if names.is_empty() {
                    "O lyrics.ovh não tem a letra dessa faixa. Tente outra versão ou outro artista.".to_string()
                } else {
                    format!(
                        "Encontrei estas faixas, mas sem letra cadastrada: {names}. Tente outra versão."
                    )
                }
            }
            LyricsError::Network(_) => {
                "A letra vem da internet e a conexão falhou. Sua escuta e sua tablatura continuam funcionando normalmente.".to_string()
            }
        }
    }
}

#[derive(Debug)]
pub struct LyricsSearchResult {
    pub sheet: SongSheet,
    pub candidates: Vec<SongCandidate>,
}

#[derive(Debug)]
enum FetchError {
    NotFound,
    Other,
    Network(String),
}

fn build_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(6))
        .timeout_read(Duration::from_secs(12))
        .timeout_write(Duration::from_secs(6))
        .user_agent(USER_AGENT)
        .build()
}

/// Codifica um componente de URL (UTF-8, espaços como %20).
pub fn url_encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn network_error_text(err: &ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, _) => format!("HTTP {code}"),
        ureq::Error::Transport(t) => t.to_string(),
    }
}

fn suggest_candidates(agent: &ureq::Agent, query: &str) -> Result<Vec<SongCandidate>, LyricsError> {
    let url = format!("{SUGGEST_URL}{}", url_encode_component(query.trim()));
    let response = agent
        .get(&url)
        .set("Accept", "application/json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => LyricsError::NotFound,
            other => LyricsError::Network(network_error_text(&other)),
        })?;
    let value: Value = response
        .into_json()
        .map_err(|e| LyricsError::Network(format!("resposta inválida: {e}")))?;
    let mut candidates: Vec<SongCandidate> = Vec::new();
    if let Some(items) = value.get("data").and_then(|d| d.as_array()) {
        for item in items {
            let title = item.get("title").and_then(|t| t.as_str()).unwrap_or("");
            let artist = item
                .get("artist")
                .and_then(|a| a.get("name"))
                .and_then(|n| n.as_str())
                .unwrap_or("");
            let title = clean_meta(title);
            let artist = clean_meta(artist);
            if title.is_empty() || artist.is_empty() {
                continue;
            }
            let candidate = SongCandidate { artist, title };
            if !candidates.iter().any(|c| {
                c.title.eq_ignore_ascii_case(&candidate.title)
                    && c.artist.eq_ignore_ascii_case(&candidate.artist)
            }) {
                candidates.push(candidate);
            }
            if candidates.len() >= 12 {
                break;
            }
        }
    }
    // Karaokê, tributos e covers costumam não ter letra; ficam para o fim.
    candidates.sort_by_key(|c| {
        let hay = format!(" {} {}", c.title, c.artist).to_lowercase();
        let penalized = [
            "karaoke",
            "tribute",
            "tributo",
            "cover",
            "instrumental",
            "backing",
        ]
        .iter()
        .any(|w| hay.contains(w));
        penalized as u8
    });
    Ok(candidates)
}

fn fetch_lyrics(agent: &ureq::Agent, artist: &str, title: &str) -> Result<String, FetchError> {
    let url = format!(
        "{LYRICS_URL}{}/{}",
        url_encode_component(artist.trim()),
        url_encode_component(title.trim())
    );
    let response = match agent.get(&url).set("Accept", "application/json").call() {
        Ok(r) => r,
        Err(ureq::Error::Status(404, _)) => return Err(FetchError::NotFound),
        Err(ureq::Error::Status(_, _)) => return Err(FetchError::Other),
        Err(ureq::Error::Transport(t)) => return Err(FetchError::Network(t.to_string())),
    };
    let value: Value = response.into_json().map_err(|_| FetchError::Other)?;
    if value.get("error").and_then(|e| e.as_str()).is_some() {
        return Err(FetchError::NotFound);
    }
    let lyrics = value
        .get("lyrics")
        .and_then(|l| l.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if lyrics.is_empty() {
        Err(FetchError::NotFound)
    } else {
        Ok(lyrics)
    }
}

fn sheet_from_candidate(candidate: &SongCandidate, raw_lyrics: &str) -> Option<SongSheet> {
    SongSheet::from_online(&candidate.title, &candidate.artist, raw_lyrics)
}

fn try_candidates(
    agent: &ureq::Agent,
    candidates: &[SongCandidate],
    limit: usize,
) -> Result<Option<SongSheet>, LyricsError> {
    let mut last_network_error: Option<String> = None;
    for candidate in candidates.iter().take(limit) {
        match fetch_lyrics(agent, &candidate.artist, &candidate.title) {
            Ok(raw) => {
                if let Some(sheet) = sheet_from_candidate(candidate, &raw) {
                    return Ok(Some(sheet));
                }
            }
            Err(FetchError::Network(msg)) => last_network_error = Some(msg),
            Err(FetchError::NotFound) | Err(FetchError::Other) => {}
        }
    }
    if let Some(msg) = last_network_error {
        // Só reporta erro de rede se nenhum candidato chegou a ser encontrado.
        if candidates.is_empty() {
            return Err(LyricsError::Network(msg));
        }
    }
    Ok(None)
}

/// Busca por texto livre: sugere faixas no lyrics.ovh e tenta a letra das primeiras.
pub fn search_lyrics_blocking(query: &str) -> Result<LyricsSearchResult, LyricsError> {
    let query = query.trim();
    if query.is_empty() {
        return Err(LyricsError::EmptyQuery);
    }
    let agent = build_agent();
    let candidates = suggest_candidates(&agent, query)?;
    if candidates.is_empty() {
        return Err(LyricsError::NotFound);
    }
    if let Some(sheet) = try_candidates(&agent, &candidates, 5)? {
        return Ok(LyricsSearchResult { sheet, candidates });
    }
    Err(LyricsError::NoLyrics(candidates))
}

/// Usa um par artista/título já conhecido (ex.: reconhecimento por áudio) e,
/// se a letra exata não existir, cai para a busca por sugestões.
pub fn lyrics_for_track_blocking(
    artist: &str,
    title: &str,
) -> Result<LyricsSearchResult, LyricsError> {
    let artist = artist.trim();
    let title = title.trim();
    if artist.is_empty() && title.is_empty() {
        return Err(LyricsError::EmptyQuery);
    }
    let agent = build_agent();
    let track = SongCandidate {
        artist: artist.to_string(),
        title: title.to_string(),
    };
    match fetch_lyrics(&agent, artist, title) {
        Ok(raw) => {
            if let Some(sheet) = sheet_from_candidate(&track, &raw) {
                return Ok(LyricsSearchResult {
                    sheet,
                    candidates: vec![track],
                });
            }
        }
        Err(FetchError::Network(msg)) => {
            return Err(LyricsError::Network(msg));
        }
        Err(_) => {}
    }
    let query = format!("{artist} {title}");
    let mut candidates = suggest_candidates(&agent, &query)?;
    if candidates.is_empty() {
        return Err(LyricsError::NoLyrics(vec![track]));
    }
    // Garante que a faixa reconhecida apareça primeiro entre as sugestões.
    if !candidates
        .iter()
        .any(|c| c.title.eq_ignore_ascii_case(title) && c.artist.eq_ignore_ascii_case(artist))
    {
        candidates.insert(0, track);
    }
    if let Some(sheet) = try_candidates(&agent, &candidates, 5)? {
        return Ok(LyricsSearchResult { sheet, candidates });
    }
    Err(LyricsError::NoLyrics(candidates))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::chord::Quality;

    fn ch(sym: &str) -> Chord {
        Chord::from_symbol(sym).unwrap()
    }

    #[test]
    fn encodes_url_components() {
        assert_eq!(
            url_encode_component("Legião Urbana"),
            "Legi%C3%A3o%20Urbana"
        );
        assert_eq!(url_encode_component("A/B?C"), "A%2FB%3FC");
    }

    #[test]
    fn parses_and_collapses_lyrics() {
        let raw = "\n\nPrimeira linha\r\n\r\n\r\nSegunda linha  \n\n";
        let sheet = SongSheet::from_online("T", "A", raw).unwrap();
        assert_eq!(sheet.lines.len(), 3);
        assert_eq!(sheet.lines[0].text, "Primeira linha");
        assert_eq!(sheet.lines[1].text, "");
        assert_eq!(sheet.lines[2].text, "Segunda linha");
    }

    #[test]
    fn spreads_chords_one_per_line_when_fewer_chords() {
        let raw = (1..=8)
            .map(|i| format!("Verso {i} da canção"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut sheet = SongSheet::from_online("T", "A", &raw).unwrap();
        let chords = [ch("G"), ch("D"), ch("Em"), ch("C")];
        sheet.set_detected_chords(&chords);
        let placed: Vec<(usize, String)> = sheet
            .lines
            .iter()
            .enumerate()
            .flat_map(|(i, l)| l.chords.iter().map(move |p| (i, p.chord.symbol())))
            .collect();
        assert_eq!(
            placed,
            vec![
                (0, "G".to_string()),
                (2, "D".to_string()),
                (4, "Em".to_string()),
                (7, "C".to_string())
            ]
        );
    }

    #[test]
    fn spreads_chords_across_words_when_more_chords_than_lines() {
        let raw = "uma duas tres quatro\ncinco seis sete oito";
        let mut sheet = SongSheet::from_online("T", "A", raw).unwrap();
        let chords: Vec<Chord> = [
            "C", "G", "Am", "F", "C", "G", "Am", "F", "C", "G", "Am", "F",
        ]
        .iter()
        .map(|s| ch(s))
        .collect();
        sheet.set_detected_chords(&chords);
        assert_eq!(sheet.chord_count(), 12);
        // O primeiro acorde fica na primeira palavra e o último na última.
        assert_eq!(sheet.lines[0].chords.first().unwrap().word, 0);
        let last = sheet.lines[1].chords.last().unwrap();
        assert_eq!(last.word, 3);
    }

    #[test]
    fn plain_export_aligns_chords_over_words() {
        let sheet = SongSheet::example_peixe_vivo();
        let text = sheet.lyrics_with_chords_plain();
        assert!(text.contains("C     G7\nPeixe vivo"), "texto:\n{text}");
        assert!(text.contains("G7        C\nSem a tua companhia"));
        assert!(text.contains("C    F       C\nComo poderei viver"));
    }

    #[test]
    fn authored_example_ignores_detected_chords() {
        let mut sheet = SongSheet::example_peixe_vivo();
        let before = sheet.lines.clone();
        sheet.set_detected_chords(&[Chord::new(0, Quality::Major)]);
        assert_eq!(before, sheet.lines);
    }

    #[test]
    #[ignore = "consulta a internet"]
    fn live_search_finds_tempo_perdido() {
        let result = search_lyrics_blocking("Legião Urbana Tempo Perdido").unwrap();
        assert_eq!(result.sheet.title.to_lowercase(), "tempo perdido");
        assert!(result
            .sheet
            .plain_lyrics()
            .contains("Todos os dias quando acordo"));
    }

    #[test]
    #[ignore = "consulta a internet"]
    fn live_track_lookup_finds_song_by_metadata() {
        let result = lyrics_for_track_blocking("Legião Urbana", "Tempo Perdido").unwrap();
        assert!(result
            .sheet
            .plain_lyrics()
            .contains("Temos todo o tempo do mundo"));
    }
}
