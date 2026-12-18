//! The ENDOOM text screen (chapter 01 §7.1), shown on the terminal when leaving.
const LOW: &str = " ☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";
const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ";

fn cp437(b: u8) -> char {
    match b {
        0..=31 => LOW.chars().nth(b as usize).unwrap(),
        127 => '⌂',
        32..=126 => b as char,
        _ => HIGH.chars().nth(b as usize - 128).unwrap(),
    }
}

/// Prints the 80x25 screen with ANSI colors, only if standard output is a terminal.
pub fn show(data: &[u8]) {
    use std::io::{IsTerminal, Write};
    if !std::io::stdout().is_terminal() || data.len() < 4000 { return; }
    const ANSI: [u8; 8] = [0, 4, 2, 6, 1, 5, 3, 7];
    let mut out = String::new();
    for row in 0..25 {
        for col in 0..80 {
            let i = (row * 80 + col) * 2;
            let (ch, attr) = (data[i], data[i + 1]);
            let fg = attr & 15;
            let bg = (attr >> 4) & 7;
            let fgc = if fg >= 8 { 90 + ANSI[fg as usize - 8] } else { 30 + ANSI[fg as usize] };
            out.push_str(&format!("\x1b[{};{}m{}", fgc, 40 + ANSI[bg as usize], cp437(ch)));
        }
        out.push_str("\x1b[0m\n");
    }
    let _ = std::io::stdout().write_all(out.as_bytes());
}
