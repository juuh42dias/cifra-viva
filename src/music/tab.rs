//! Tablatura de seis cordas derivada das posições dos acordes.

use super::chord::Chord;
use super::shapes::shape_for;
use super::theory::STRING_LABELS_TOP_DOWN;

/// Largura interna de cada coluna de tablatura, em caracteres.
pub const TAB_COL_INNER: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabColumn {
    pub chord: Chord,
    pub symbol: String,
    /// Casas da 1ª (aguda) para a 6ª (grave) corda; -1 = abafada.
    pub frets: [i8; 6],
}

impl TabColumn {
    pub fn from_chord(chord: Chord) -> Self {
        let shape = shape_for(chord);
        Self {
            chord,
            symbol: chord.symbol(),
            frets: shape.frets_top_down(),
        }
    }
}

pub fn make_columns(chords: &[Chord]) -> Vec<TabColumn> {
    chords.iter().copied().map(TabColumn::from_chord).collect()
}

/// Divide as colunas em grupos (sistemas) de até `max_cols` colunas.
pub fn chunk_columns(cols: &[TabColumn], max_cols: usize) -> Vec<&[TabColumn]> {
    let max_cols = max_cols.max(1);
    cols.chunks(max_cols).collect()
}

/// Conteúdo de uma célula da tablatura: casa centrada entre traços.
pub fn cell_text(fret: i8, width: usize) -> String {
    if fret < 0 {
        return "-".repeat(width);
    }
    let digits = fret.to_string();
    let pad = width.saturating_sub(digits.len());
    let left = pad / 2;
    let right = pad - left;
    format!("{}{}{}", "-".repeat(left), digits, "-".repeat(right))
}

pub fn center_text(text: &str, width: usize) -> String {
    let len = text.chars().count();
    if len >= width {
        return text.to_string();
    }
    let pad = width - len;
    let left = pad / 2;
    let right = pad - left;
    format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
}

/// Linha de nomes de acordes alinhada às colunas de um grupo.
pub fn header_line(cols: &[TabColumn]) -> String {
    let cells: Vec<String> = cols
        .iter()
        .map(|c| center_text(&c.symbol, TAB_COL_INNER))
        .collect();
    format!("  {}", cells.join(" "))
}

/// Renderiza um grupo de colunas como tablatura ASCII.
pub fn render_group(cols: &[TabColumn]) -> String {
    let mut out = String::new();
    out.push_str(&header_line(cols));
    out.push('\n');
    for (string, label) in STRING_LABELS_TOP_DOWN.iter().enumerate() {
        out.push_str(label);
        out.push('|');
        for col in cols {
            out.push_str(&cell_text(col.frets[string], TAB_COL_INNER));
            out.push('|');
        }
        out.push('\n');
    }
    out
}

/// Tablatura completa, com sistemas de `max_cols` colunas separados por linha em branco.
pub fn render_tab_text(cols: &[TabColumn], max_cols: usize) -> String {
    let groups = chunk_columns(cols, max_cols);
    groups
        .iter()
        .map(|g| render_group(g))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chords(symbols: &[&str]) -> Vec<Chord> {
        symbols
            .iter()
            .map(|s| Chord::from_symbol(s).unwrap())
            .collect()
    }

    #[test]
    fn cells_are_centered_dashes() {
        assert_eq!(cell_text(3, 5), "--3--");
        assert_eq!(cell_text(10, 5), "-10--");
        assert_eq!(cell_text(0, 6), "--0---");
        assert_eq!(cell_text(-1, 5), "-----");
    }

    #[test]
    fn renders_known_progression() {
        let cols = make_columns(&chords(&["G", "D", "Em", "C"]));
        let tab = render_tab_text(&cols, 4);
        let expected = concat!(
            "    G      D      Em     C   \n",
            "e|--3---|--2---|--0---|--0---|\n",
            "B|--0---|--3---|--0---|--1---|\n",
            "G|--0---|--2---|--0---|--0---|\n",
            "D|--0---|--0---|--2---|--2---|\n",
            "A|--2---|------|--2---|--3---|\n",
            "E|--3---|------|--0---|------|\n",
        );
        assert_eq!(tab, expected);
    }

    #[test]
    fn wraps_into_systems() {
        let cols = make_columns(&chords(&["C", "G", "Am", "F", "C", "G"]));
        let groups = chunk_columns(&cols, 4);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].len(), 4);
        assert_eq!(groups[1].len(), 2);
    }
}
