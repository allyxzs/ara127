//! Núcleo do ARA 127 Oratória Essencial.
//!
//! Falar em público com estrutura e confiança, sem sair da máquina:
//! o roteiro é montado por blocos (abertura, contexto, ponto,
//! exemplo, contraponto, fechamento), o tempo de fala é estimado
//! pelo ritmo em palavras por minuto, e a análise aponta muletas de
//! fala, frases longas demais para respirar, transições entre
//! blocos e um índice de preparo transparente, com plano de treino.

use crate::json;
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA_PADRAO: u16 = 1270;
pub const DATA_REFERENCIA: &str = "2026-12-16";
pub const RITMO_PADRAO: f64 = 130.0; // palavras por minuto, fala pausada

pub const TIPOS_BLOCO: [&str; 6] = [
    "abertura",
    "contexto",
    "ponto",
    "exemplo",
    "contraponto",
    "fechamento",
];

const MULETAS: [&str; 11] = [
    "né",
    "tipo",
    "então",
    "aí",
    "assim",
    "sabe",
    "hã",
    "basicamente",
    "literalmente",
    "na verdade",
    "entendeu",
];

const TRANSICOES: [&str; 14] = [
    "primeiro",
    "segundo",
    "terceiro",
    "por exemplo",
    "além disso",
    "por outro lado",
    "em resumo",
    "para fechar",
    "portanto",
    "mas ",
    "porém",
    "antes de",
    "agora",
    "foi olhando",
];

#[derive(Debug, Clone)]
pub struct Bloco {
    pub tipo: String,
    pub titulo: String,
    pub texto: String,
}

#[derive(Debug, Clone)]
pub struct Roteiro {
    pub titulo: String,
    pub alvo_min: f64,
    pub ritmo_ppm: f64,
    pub blocos: Vec<Bloco>,
}

#[derive(Debug, Clone)]
pub struct BlocoAnalisado {
    pub indice: usize,
    pub tipo: String,
    pub titulo: String,
    pub texto: String,
    pub palavras: usize,
    pub segundos: f64,
    pub inicio_seg: f64,
    pub fim_seg: f64,
    pub frases: usize,
    pub frase_mais_longa: usize,
    pub muletas: usize,
    pub tem_transicao: bool,
    pub perguntas: usize,
}

#[derive(Debug, Clone)]
pub struct Analise {
    pub titulo: String,
    pub alvo_min: f64,
    pub ritmo_ppm: f64,
    pub blocos: Vec<BlocoAnalisado>,
    pub total_palavras: usize,
    pub total_seg: f64,
    pub diferenca_seg: f64,
    pub dentro_do_alvo: bool,
    pub tem_abertura: bool,
    pub tem_fechamento: bool,
    pub tem_exemplo: bool,
    pub tem_contraponto: bool,
    pub ordem_ok: bool,
    pub blocos_com_transicao: usize,
    pub muletas_total: usize,
    pub muletas_detalhe: Vec<(String, usize)>,
    pub frases_longas: usize,
    pub perguntas: usize,
    pub indice_preparo: i64,
    pub sugestoes: Vec<String>,
    pub plano_treino: Vec<String>,
}

pub fn contar_palavras(texto: &str) -> usize {
    texto
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'')
        .filter(|p| p.chars().any(|c| c.is_alphanumeric()))
        .count()
}

fn frases(texto: &str) -> Vec<String> {
    let mut resultado = Vec::new();
    let mut atual = String::new();
    for c in texto.chars() {
        atual.push(c);
        if matches!(c, '.' | '!' | '?' | '…') {
            let frase = atual.trim().to_string();
            if frase.len() > 1 {
                resultado.push(frase);
            }
            atual = String::new();
        }
    }
    let resto = atual.trim().to_string();
    if resto.len() > 1 {
        resultado.push(resto);
    }
    resultado
}

fn contar_ocorrencias(texto_baixo: &str, termo: &str) -> usize {
    // Conta com fronteira de palavra simples (espaço/pontuação).
    let mut total = 0;
    let mut resto = texto_baixo;
    while let Some(pos) = resto.find(termo) {
        let antes_ok = pos == 0
            || !resto[..pos].chars().last().map(|c| c.is_alphanumeric()).unwrap_or(false);
        let depois = &resto[pos + termo.len()..];
        let depois_ok = depois
            .chars()
            .next()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        if antes_ok && depois_ok {
            total += 1;
        }
        resto = &resto[pos + termo.len()..];
    }
    total
}

pub fn parse_roteiro(entrada: &str) -> Result<Roteiro, String> {
    let valor = json::analisar(entrada)?;
    let obj = valor
        .objeto()
        .ok_or("roteiro precisa ser um objeto JSON")?;
    let titulo = obj
        .get("titulo")
        .and_then(|v| v.texto())
        .unwrap_or("Fala sem título")
        .to_string();
    let alvo_min = obj.get("alvo_min").and_then(|v| v.numero()).unwrap_or(5.0);
    if !(0.5..=180.0).contains(&alvo_min) {
        return Err(format!("alvo_min fora do intervalo (0,5 a 180): {alvo_min}"));
    }
    let ritmo_ppm = obj
        .get("ritmo_ppm")
        .and_then(|v| v.numero())
        .unwrap_or(RITMO_PADRAO);
    if !(60.0..=220.0).contains(&ritmo_ppm) {
        return Err(format!("ritmo_ppm fora do intervalo (60 a 220): {ritmo_ppm}"));
    }
    let blocos_brutos = obj
        .get("blocos")
        .and_then(|v| v.lista())
        .ok_or("roteiro precisa de \"blocos\": [...]")?;
    if blocos_brutos.is_empty() || blocos_brutos.len() > 40 {
        return Err("roteiro precisa de 1 a 40 blocos".to_string());
    }
    let mut blocos = Vec::new();
    for (i, bruto) in blocos_brutos.iter().enumerate() {
        let tipo = bruto
            .campo("tipo")
            .and_then(|v| v.texto())
            .ok_or_else(|| format!("bloco {} sem \"tipo\"", i + 1))?
            .to_lowercase();
        if !TIPOS_BLOCO.contains(&tipo.as_str()) {
            return Err(format!(
                "bloco {} com tipo desconhecido {tipo:?} (use: {})",
                i + 1,
                TIPOS_BLOCO.join(", ")
            ));
        }
        let texto = bruto
            .campo("texto")
            .and_then(|v| v.texto())
            .ok_or_else(|| format!("bloco {} sem \"texto\"", i + 1))?
            .trim()
            .to_string();
        if texto.chars().count() < 10 {
            return Err(format!("bloco {} com texto curto demais", i + 1));
        }
        if texto.chars().count() > 20000 {
            return Err(format!("bloco {} com texto grande demais", i + 1));
        }
        let titulo_bloco = bruto
            .campo("titulo")
            .and_then(|v| v.texto())
            .unwrap_or(&tipo)
            .to_string();
        blocos.push(Bloco {
            tipo,
            titulo: titulo_bloco,
            texto,
        });
    }
    Ok(Roteiro {
        titulo,
        alvo_min,
        ritmo_ppm,
        blocos,
    })
}

pub fn analisar(roteiro: &Roteiro) -> Analise {
    let mut blocos = Vec::new();
    let mut relogio = 0.0;
    let mut muletas_mapa: BTreeMap<String, usize> = BTreeMap::new();
    for (i, bloco) in roteiro.blocos.iter().enumerate() {
        let palavras = contar_palavras(&bloco.texto);
        let segundos = palavras as f64 / roteiro.ritmo_ppm * 60.0;
        let frases_bloco = frases(&bloco.texto);
        let frase_mais_longa = frases_bloco
            .iter()
            .map(|f| contar_palavras(f))
            .max()
            .unwrap_or(0);
        let texto_baixo = bloco.texto.to_lowercase();
        let mut muletas = 0;
        for muleta in MULETAS {
            let n = contar_ocorrencias(&texto_baixo, muleta);
            if n > 0 {
                muletas += n;
                *muletas_mapa.entry(muleta.to_string()).or_insert(0) += n;
            }
        }
        let tem_transicao = TRANSICOES
            .iter()
            .any(|t| texto_baixo.contains(t));
        blocos.push(BlocoAnalisado {
            indice: i + 1,
            tipo: bloco.tipo.clone(),
            titulo: bloco.titulo.clone(),
            texto: bloco.texto.clone(),
            palavras,
            segundos,
            inicio_seg: relogio,
            fim_seg: relogio + segundos,
            frases: frases_bloco.len(),
            frase_mais_longa,
            muletas,
            tem_transicao,
            perguntas: bloco.texto.matches('?').count(),
        });
        relogio += segundos;
    }

    let total_palavras: usize = blocos.iter().map(|b| b.palavras).sum();
    let total_seg = relogio;
    let alvo_seg = roteiro.alvo_min * 60.0;
    let diferenca_seg = total_seg - alvo_seg;
    let dentro_do_alvo = diferenca_seg.abs() <= alvo_seg * 0.10;
    let tem = |tipo: &str| blocos.iter().any(|b| b.tipo == tipo);
    let tem_abertura = tem("abertura");
    let tem_fechamento = tem("fechamento");
    let tem_exemplo = tem("exemplo");
    let tem_contraponto = tem("contraponto");
    let ordem_ok = blocos.first().map(|b| b.tipo.as_str()) == Some("abertura")
        && blocos.last().map(|b| b.tipo.as_str()) == Some("fechamento");
    let blocos_com_transicao = blocos.iter().skip(1).filter(|b| b.tem_transicao).count();
    let muletas_total: usize = blocos.iter().map(|b| b.muletas).sum();
    let mut muletas_detalhe: Vec<(String, usize)> = muletas_mapa.into_iter().collect();
    muletas_detalhe.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let frases_longas = blocos
        .iter()
        .flat_map(|b| frases(&b.texto))
        .filter(|f| contar_palavras(f) > 25)
        .count();
    let perguntas: usize = blocos.iter().map(|b| b.perguntas).sum();

    // Índice de preparo transparente (0–100): tempo no alvo 30,
    // estrutura 30, transições 15, fluidez 25 (muletas e frases
    // longas descontam).
    let desvio = (diferenca_seg.abs() / alvo_seg).min(1.0);
    let mut indice = 30.0 * (1.0 - desvio).max(0.0);
    if tem_abertura {
        indice += 10.0;
    }
    if tem_fechamento {
        indice += 10.0;
    }
    if tem_exemplo {
        indice += 5.0;
    }
    if tem_contraponto {
        indice += 5.0;
    }
    let blocos_depois = blocos.len().saturating_sub(1).max(1) as f64;
    indice += 15.0 * blocos_com_transicao as f64 / blocos_depois;
    let mut fluidez = 25.0;
    fluidez -= (muletas_total as f64 * 2.0).min(15.0);
    fluidez -= (frases_longas as f64 * 3.0).min(10.0);
    indice += fluidez.max(0.0);
    let indice_preparo = indice.round().clamp(0.0, 100.0) as i64;

    let mut sugestoes = Vec::new();
    if diferenca_seg > alvo_seg * 0.10 {
        sugestoes.push(format!(
            "Você está {} acima do alvo: corte um exemplo ou encurte o contexto.",
            formatar_tempo(diferenca_seg)
        ));
    } else if diferenca_seg < -alvo_seg * 0.10 {
        sugestoes.push(format!(
            "Você está {} abaixo do alvo: some um exemplo concreto ou uma pausa planejada.",
            formatar_tempo(-diferenca_seg)
        ));
    }
    if !tem_abertura {
        sugestoes.push("Falta abertura: comece com pergunta, cena ou número que prenda nos primeiros 30 segundos.".to_string());
    }
    if !tem_fechamento {
        sugestoes.push("Falta fechamento: termine com pedido claro ou frase que fique na cabeça.".to_string());
    }
    if !tem_exemplo {
        sugestoes.push("Falta exemplo: uma história concreta vale mais que três adjetivos.".to_string());
    }
    if !tem_contraponto {
        sugestoes.push("Falta contraponto: responda à objeção mais óbvia antes que perguntem.".to_string());
    }
    if muletas_total >= 3 {
        let pior = &muletas_detalhe[0];
        sugestoes.push(format!(
            "{} muleta(s) de fala (a campeã é “{}” ×{}): troque por pausa silenciosa.",
            muletas_total, pior.0, pior.1
        ));
    }
    if frases_longas > 0 {
        sugestoes.push(format!(
            "{frases_longas} frase(s) com mais de 25 palavras: quebre para respirar sem perder o fio."
        ));
    }
    if sugestoes.is_empty() {
        sugestoes.push("Roteiro redondo: tempo, estrutura e fluidez no lugar. Agora é treino.".to_string());
    }

    let plano_treino = vec![
        format!(
            "Ensaio 1 — leitura cronometrada: fale o roteiro inteiro mirando {} (alvo {}).",
            formatar_tempo(total_seg),
            formatar_tempo(alvo_seg)
        ),
        "Ensaio 2 — só a abertura, três vezes seguidas, até sair sem olhar.".to_string(),
        "Ensaio 3 — grave o áudio no celular e conte as muletas ouvindo.".to_string(),
        format!(
            "Ensaio 4 — de pé, com o cronômetro da página: confira se cada bloco termina perto do marco ({} blocos).",
            blocos.len()
        ),
        "Dia da fala — chegue 10 minutos antes, água por perto, primeira frase decorada.".to_string(),
    ];

    Analise {
        titulo: roteiro.titulo.clone(),
        alvo_min: roteiro.alvo_min,
        ritmo_ppm: roteiro.ritmo_ppm,
        blocos,
        total_palavras,
        total_seg,
        diferenca_seg,
        dentro_do_alvo,
        tem_abertura,
        tem_fechamento,
        tem_exemplo,
        tem_contraponto,
        ordem_ok,
        blocos_com_transicao,
        muletas_total,
        muletas_detalhe,
        frases_longas,
        perguntas,
        indice_preparo,
        sugestoes,
        plano_treino,
    }
}

pub fn formatar_tempo(segundos: f64) -> String {
    let total = segundos.round() as i64;
    let sinal = if total < 0 { "-" } else { "" };
    let abs = total.abs();
    format!("{sinal}{}:{:02}", abs / 60, abs % 60)
}

fn fmt_num(valor: f64) -> String {
    if (valor.fract()).abs() < 0.05 {
        format!("{}", valor.round() as i64)
    } else {
        format!("{valor:.1}").replace('.', ",")
    }
}

pub fn relatorio(a: &Analise) -> String {
    let mut linhas = vec![
        format!("“{}”", a.titulo),
        format!(
            "{} blocos · {} palavras · ritmo de {} palavras/min",
            a.blocos.len(),
            a.total_palavras,
            fmt_num(a.ritmo_ppm)
        ),
        format!(
            "Tempo estimado {} · alvo {} · diferença {} ({})",
            formatar_tempo(a.total_seg),
            formatar_tempo(a.alvo_min * 60.0),
            formatar_tempo(a.diferenca_seg),
            if a.dentro_do_alvo {
                "dentro do alvo"
            } else {
                "fora do alvo"
            }
        ),
        format!(
            "Índice de preparo {}/100 · muletas {} · frases longas {} · perguntas {}",
            a.indice_preparo, a.muletas_total, a.frases_longas, a.perguntas
        ),
        String::new(),
        "Roteiro por blocos (marcos do cronômetro):".to_string(),
    ];
    for b in &a.blocos {
        linhas.push(format!(
            "  [{:02}] {:<12} {:<28} {} palavras · {} ({} → {})",
            b.indice,
            b.tipo.to_uppercase(),
            b.titulo,
            b.palavras,
            formatar_tempo(b.segundos),
            formatar_tempo(b.inicio_seg),
            formatar_tempo(b.fim_seg)
        ));
    }
    linhas.push(String::new());
    linhas.push("Sugestões:".to_string());
    for s in &a.sugestoes {
        linhas.push(format!("  🎤 {s}"));
    }
    linhas.push(String::new());
    linhas.push("Plano de treino:".to_string());
    for p in &a.plano_treino {
        linhas.push(format!("  · {p}"));
    }
    linhas.push(String::new());
    linhas.push(
        "Estimativa local pelo ritmo de fala — o cronômetro do ensaio é a prova real."
            .to_string(),
    );
    linhas.join("\n") + "\n"
}

pub fn analise_json(a: &Analise) -> String {
    let blocos: Vec<String> = a
        .blocos
        .iter()
        .map(|b| {
            format!(
                "{{\"indice\":{},\"tipo\":{},\"titulo\":{},\"texto\":{},\"palavras\":{},\"segundos\":{:.1},\"inicio_seg\":{:.1},\"fim_seg\":{:.1},\"frases\":{},\"frase_mais_longa\":{},\"muletas\":{},\"tem_transicao\":{},\"perguntas\":{}}}",
                b.indice,
                json::texto(&b.tipo),
                json::texto(&b.titulo),
                json::texto(&b.texto),
                b.palavras,
                b.segundos,
                b.inicio_seg,
                b.fim_seg,
                b.frases,
                b.frase_mais_longa,
                b.muletas,
                b.tem_transicao,
                b.perguntas
            )
        })
        .collect();
    let muletas: Vec<String> = a
        .muletas_detalhe
        .iter()
        .map(|(m, n)| format!("{{\"muleta\":{},\"vezes\":{}}}", json::texto(m), n))
        .collect();
    let lista_textos = |itens: &[String]| -> String {
        let partes: Vec<String> = itens.iter().map(|s| json::texto(s)).collect();
        format!("[{}]", partes.join(","))
    };
    format!(
        "{{\"titulo\":{},\"alvo_min\":{},\"ritmo_ppm\":{},\"blocos\":[{}],\"total_palavras\":{},\"total_seg\":{:.1},\"diferenca_seg\":{:.1},\"dentro_do_alvo\":{},\"tem_abertura\":{},\"tem_fechamento\":{},\"tem_exemplo\":{},\"tem_contraponto\":{},\"ordem_ok\":{},\"blocos_com_transicao\":{},\"muletas_total\":{},\"muletas_detalhe\":[{}],\"frases_longas\":{},\"perguntas\":{},\"indice_preparo\":{},\"sugestoes\":{},\"plano_treino\":{}}}",
        json::texto(&a.titulo),
        a.alvo_min,
        a.ritmo_ppm,
        blocos.join(","),
        a.total_palavras,
        a.total_seg,
        a.diferenca_seg,
        a.dentro_do_alvo,
        a.tem_abertura,
        a.tem_fechamento,
        a.tem_exemplo,
        a.tem_contraponto,
        a.ordem_ok,
        a.blocos_com_transicao,
        a.muletas_total,
        muletas.join(","),
        a.frases_longas,
        a.perguntas,
        a.indice_preparo,
        lista_textos(&a.sugestoes),
        lista_textos(&a.plano_treino)
    )
}

pub fn demo_roteiro() -> Roteiro {
    let bruto = include_str!("../exemplo/roteiro.json");
    parse_roteiro(bruto).expect("roteiro de exemplo válido")
}

pub fn demo() -> Analise {
    analisar(&demo_roteiro())
}

pub fn demo_json() -> String {
    format!(
        "{{\"ok\":true,\"data_referencia\":{},\"analise\":{}}}",
        json::texto(DATA_REFERENCIA),
        analise_json(&demo())
    )
}

pub fn relatorio_demo() -> String {
    format!(
        "ARA 127 · Oratória Essencial — demonstração (offline, roteiro fictício)\n\
         Abertura que prende, exemplo que prova, fechamento que fica.\n\
         Data de referência fixa: {DATA_REFERENCIA}\n\n{}",
        relatorio(&demo())
    )
}
