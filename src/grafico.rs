//! SVG determinístico gerado pelo próprio código: segundos por
//! bloco do roteiro da demonstração, no vinho/rosa da UI.

use crate::nucleo::{demo, formatar_tempo};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const CORES: [&str; 6] = ["#fb7185", "#f43f5e", "#e11d48", "#fda4af", "#be123c", "#fda4af"];

pub fn grafico_svg() -> String {
    let a = demo();
    let max = a
        .blocos
        .iter()
        .map(|b| b.segundos)
        .fold(1.0_f64, f64::max);
    let largura = 760;
    let topo = 104;
    let altura_barra = 40;
    let altura = topo + a.blocos.len() * altura_barra + 84;
    let x0 = 210;
    let largura_max = 400.0;
    let mut partes = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\" role=\"img\">"
        ),
        format!("<rect width=\"{largura}\" height=\"{altura}\" fill=\"#1a050d\"/>"),
        "<text x=\"32\" y=\"42\" font-family=\"Georgia, serif\" font-size=\"25\" fill=\"#ffe4e6\">ARA 127 · tempo por bloco da demonstração</text>".to_string(),
        format!(
            "<text x=\"32\" y=\"68\" font-family=\"monospace\" font-size=\"13\" fill=\"#fda4af\">{}</text>",
            esc(&a.titulo)
        ),
        format!(
            "<text x=\"32\" y=\"88\" font-family=\"monospace\" font-size=\"13\" fill=\"#fda4af\">total {} · alvo {} · índice de preparo {}/100 · {} palavras</text>",
            formatar_tempo(a.total_seg),
            formatar_tempo(a.alvo_min * 60.0),
            a.indice_preparo,
            a.total_palavras
        ),
    ];
    for (i, bloco) in a.blocos.iter().enumerate() {
        let y = topo + i * altura_barra;
        let w = ((bloco.segundos / max) * largura_max).round().max(3.0) as i64;
        let cor = CORES[i % CORES.len()];
        partes.push(format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"end\" font-family=\"monospace\" font-size=\"14\" fill=\"#ffe4e6\">{} · {}</text>",
            x0 - 12,
            y + 19,
            esc(&bloco.tipo),
            formatar_tempo(bloco.inicio_seg)
        ));
        partes.push(format!(
            "<rect x=\"{x0}\" y=\"{y}\" width=\"{w}\" height=\"24\" rx=\"6\" fill=\"{cor}\"/>"
        ));
        partes.push(format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"14\" fill=\"#ffe4e6\">{} · {} palavras</text>",
            x0 + w + 12,
            y + 19,
            formatar_tempo(bloco.segundos),
            bloco.palavras
        ));
    }
    let y_rodape = topo + a.blocos.len() * altura_barra + 36;
    partes.push(format!(
        "<text x=\"32\" y=\"{y_rodape}\" font-family=\"monospace\" font-size=\"13\" fill=\"#fda4af\">muletas {} · frases longas {} · transições em {}/{} blocos</text>",
        a.muletas_total,
        a.frases_longas,
        a.blocos_com_transicao,
        a.blocos.len().saturating_sub(1)
    ));
    partes.push(format!(
        "<text x=\"32\" y=\"{}\" font-family=\"monospace\" font-size=\"13\" fill=\"#fda4af\">estimativa local determinística · offline · 127.0.0.1:1270</text>",
        y_rodape + 24
    ));
    partes.push("</svg>".to_string());
    partes.join("\n") + "\n"
}
