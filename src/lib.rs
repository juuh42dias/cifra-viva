//! Cifra Viva — biblioteca principal do aplicativo.
//!
//! Módulos independentes de interface:
//! - [`audio`]: captura do microfone (cpal/CoreAudio);
//! - [`dsp`]: altura (YIN), cromagrama, acordes, estabilização e análise;
//! - [`music`]: teoria, vocabulário de acordes, posições e tablatura;
//! - [`lyrics`]: busca de letras online e cifra sobre a letra;
//! - [`timeline`] e [`export`]: sequência de acordes e exportação em texto.

pub mod app;
pub mod audio;
pub mod dsp;
pub mod export;
pub mod lyrics;
pub mod music;
pub mod theme;
pub mod timeline;
pub mod widgets;
