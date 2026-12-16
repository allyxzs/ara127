//! ARA 127 — Oratória Essencial (CLI + servidor local 127.0.0.1:1270).

use ara127::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 127 · Oratória Essencial 1.0.0
Abertura que prende, exemplo que prova, fechamento que fica.

Falar em público com estrutura e confiança: roteiro montado por
blocos (abertura, contexto, ponto, exemplo, contraponto,
fechamento), tempo estimado pelo ritmo de fala, muletas e frases
longas apontadas, índice de preparo transparente e plano de
treino com cronômetro. Tudo local, sem crates externas.

Uso:
  ./bin/ara127 demo                      demonstração offline (roteiro fictício)
  ./bin/ara127 demo --json               a mesma demo em JSON
  ./bin/ara127 analisar exemplo/roteiro.json
                                         analisa {\"titulo\":...,\"alvo_min\":4,\"blocos\":[...]}
  ./bin/ara127 analisar meu.json --json
  ./bin/ara127 grafico [arquivo]         SVG determinístico (padrão: stdout)
  ./bin/ara127 serve [--porta 1270]      palco em http://127.0.0.1:1270/
  ./bin/ara127 --version                 versão
  ./bin/ara127 help                      esta ajuda
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn responder_erro(fluxo: &mut TcpStream, status: &str, mensagem: &str) {
    responder(
        fluxo,
        status,
        "application/json; charset=utf-8",
        &format!("{{\"ok\":false,\"erro\":{}}}", json::texto(mensagem)),
    );
}

fn atender(mut fluxo: TcpStream) {
    // Lê cabeçalho e corpo respeitando Content-Length (limite 256 KiB).
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut corpo_esperado: Option<usize> = None;
    loop {
        let lidos = match fluxo.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 300 * 1024 {
            responder_erro(&mut fluxo, "400 Bad Request", "corpo grande demais");
            return;
        }
        if corpo_esperado.is_none() {
            if let Some(pos) = dados
                .windows(4)
                .position(|j| j == b"\r\n\r\n")
            {
                let cabecalho = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                let tamanho = cabecalho
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:"))
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                corpo_esperado = Some(pos + 4 + tamanho);
            }
        }
        if let Some(esperado) = corpo_esperado {
            if dados.len() >= esperado {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (
        linha.next().unwrap_or(""),
        linha.next().unwrap_or("").split('?').next().unwrap_or(""),
    );
    match (metodo, caminho) {
        ("GET", "/") => responder(
            &mut fluxo,
            "200 OK",
            "text/html; charset=utf-8",
            web::PAGINA,
        ),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara127\",\"nome\":\"Oratória Essencial\",\"versao\":\"{}\",\"porta\":{}}}",
                nucleo::VERSAO,
                nucleo::PORTA_PADRAO
            ),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo_json(),
        ),
        ("POST", "/api/analisar") => match nucleo::parse_roteiro(&corpo) {
            Ok(roteiro) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &format!(
                    "{{\"ok\":true,\"analise\":{}}}",
                    nucleo::analise_json(&nucleo::analisar(&roteiro))
                ),
            ),
            Err(e) => responder_erro(&mut fluxo, "400 Bad Request", &e),
        },
        ("GET", "/api/analisar") => {
            responder_erro(&mut fluxo, "405 Method Not Allowed", "use POST /api/analisar")
        }
        ("POST", "/") | ("POST", "/api/health") | ("POST", "/api/demo") => {
            responder_erro(&mut fluxo, "405 Method Not Allowed", "método não permitido")
        }
        _ => responder_erro(&mut fluxo, "404 Not Found", "rota não encontrada"),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 127 · Oratória Essencial em http://127.0.0.1:{porta}/");
    println!("Palco vinho aberto. Ctrl+C para fechar a cortina.");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "help" | "--help" | "-h" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "-v" | "version" => {
            println!("ara127 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            if resto.iter().any(|a| a == "--json") {
                println!("{}", nucleo::demo_json());
            } else {
                print!("{}", nucleo::relatorio_demo());
            }
            Ok(())
        }
        "analisar" => {
            let caminho = resto
                .iter()
                .find(|a| !a.starts_with("--"))
                .ok_or("uso: analisar <arquivo.json>")?;
            let bruto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))?;
            let roteiro = nucleo::parse_roteiro(&bruto)?;
            let analise = nucleo::analisar(&roteiro);
            if resto.iter().any(|a| a == "--json") {
                println!(
                    "{{\"ok\":true,\"analise\":{}}}",
                    nucleo::analise_json(&analise)
                );
            } else {
                print!("{}", nucleo::relatorio(&analise));
            }
            Ok(())
        }
        "grafico" => {
            let svg = grafico::grafico_svg();
            match resto.iter().find(|a| !a.starts_with("--")) {
                Some(destino) => {
                    if let Some(pai) = std::path::Path::new(destino).parent() {
                        if !pai.as_os_str().is_empty() {
                            std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                        }
                    }
                    std::fs::write(destino, svg).map_err(|e| e.to_string())?;
                    println!("gráfico em {destino}");
                }
                None => print!("{svg}"),
            }
            Ok(())
        }
        "serve" => {
            let porta: u16 = match opcao(resto, "--porta") {
                Some(bruta) => bruta
                    .parse()
                    .map_err(|_| format!("porta inválida: {bruta}"))?,
                None => nucleo::PORTA_PADRAO,
            };
            if porta == 0 {
                return Err("porta inválida: 0".to_string());
            }
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
