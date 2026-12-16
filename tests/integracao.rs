use ara127::{grafico, json, nucleo};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command};
use std::time::Duration;

fn roteiro_simples() -> nucleo::Roteiro {
    nucleo::parse_roteiro(
        r#"{"titulo":"Teste","alvo_min":1,"ritmo_ppm":120,"blocos":[
        {"tipo":"abertura","titulo":"Oi","texto":"Bom dia, pessoal. Hoje eu vou contar uma história curta e boa."},
        {"tipo":"fechamento","titulo":"Tchau","texto":"Para fechar, obrigado pela atenção de todo mundo aqui hoje."}]}"#,
    )
    .unwrap()
}

#[test]
fn parse_e_tempo_por_bloco() {
    let a = nucleo::analisar(&roteiro_simples());
    assert_eq!(a.blocos.len(), 2);
    assert!(a.total_palavras > 15);
    assert!(a.blocos[1].inicio_seg > 0.0);
    assert!((a.blocos[1].fim_seg - a.total_seg).abs() < 0.01);
    assert!(a.tem_abertura && a.tem_fechamento && a.ordem_ok);
}

#[test]
fn tipo_desconhecido_e_erro() {
    let erro = nucleo::parse_roteiro(
        r#"{"blocos":[{"tipo":"danca","texto":"texto qualquer aqui"}]}"#,
    )
    .unwrap_err();
    assert!(erro.contains("tipo desconhecido"));
}

#[test]
fn muletas_e_frases_longas_descontam() {
    let roteiro = nucleo::parse_roteiro(
        r#"{"titulo":"Travado","alvo_min":2,"blocos":[
        {"tipo":"ponto","titulo":"P","texto":"Então, né, tipo assim, a gente vai basicamente falar de muitas coisas diferentes ao mesmo tempo sem parar para respirar direito durante a apresentação inteira do projeto para a turma toda reunida aqui."}]}"#,
    )
    .unwrap();
    let a = nucleo::analisar(&roteiro);
    assert!(a.muletas_total >= 4, "muletas: {}", a.muletas_total);
    assert_eq!(a.frases_longas, 1);
    assert!(!a.tem_abertura);
    assert!(a.indice_preparo < 60);
}

#[test]
fn demo_valores_conferidos() {
    let a = nucleo::demo();
    assert_eq!(a.blocos.len(), 6);
    assert_eq!(a.total_palavras, 315);
    assert_eq!(nucleo::formatar_tempo(a.total_seg), "2:25");
    assert!(a.dentro_do_alvo);
    assert_eq!(a.indice_preparo, 96);
    assert_eq!(a.muletas_total, 0);
    assert_eq!(a.perguntas, 3);
    assert!(nucleo::relatorio_demo().contains("cronômetro do ensaio é a prova real"));
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    assert!(grafico::grafico_svg().contains("#fb7185"));
    assert!(grafico::grafico_svg().contains("2:25"));
}

#[test]
fn json_aninhado_e_escape() {
    let valor = json::analisar(r#"{"a":[1,"dois",true,null],"b":{"c":2.5}}"#).unwrap();
    assert_eq!(valor.campo("a").unwrap().lista().unwrap().len(), 4);
    assert_eq!(
        valor.campo("b").unwrap().campo("c").unwrap().numero(),
        Some(2.5)
    );
    assert_eq!(json::texto("a\"b\nc"), "\"a\\\"b\\nc\"");
    assert!(json::analisar("{quebrado").is_err());
}

#[test]
fn formatar_tempo() {
    assert_eq!(nucleo::formatar_tempo(0.0), "0:00");
    assert_eq!(nucleo::formatar_tempo(145.0), "2:25");
    assert_eq!(nucleo::formatar_tempo(-65.0), "-1:05");
}

struct ServidorTeste(Child);

impl Drop for ServidorTeste {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn chamar(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_erros() {
    let porta = 12799;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara127"))
        .args(["serve", "--porta", &porta.to_string()])
        .spawn()
        .unwrap();
    let _servidor = ServidorTeste(filho);
    // Espera o servidor abrir (no máximo ~5 s).
    let mut abriu = false;
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            abriu = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(abriu, "servidor não abriu");

    let health = chamar(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"));
    assert!(health.contains("\"agente\":\"ara127\""));
    assert!(health.contains("\"porta\":1270"));

    let pagina = chamar(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Oratória Essencial"));
    assert!(pagina.contains("Cronômetro de treino"));
    assert!(!pagina.contains("https://"));

    let demo = chamar(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"indice_preparo\":96"));

    let corpo = r#"{"titulo":"T","alvo_min":1,"blocos":[{"tipo":"abertura","titulo":"Oi","texto":"Bom dia, pessoal, hoje tem história boa para contar aqui."}]}"#;
    let post = chamar(
        porta,
        &format!(
            "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("200 OK"));
    assert!(post.contains("\"total_palavras\""));

    let ruim = chamar(
        porta,
        "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\n{}",
    );
    assert!(ruim.contains("400"));
    assert!(chamar(porta, "GET /api/nada HTTP/1.1\r\nHost: x\r\n\r\n").contains("404"));
    assert!(chamar(porta, "GET /api/analisar HTTP/1.1\r\nHost: x\r\n\r\n").contains("405"));
    assert_eq!(nucleo::PORTA_PADRAO, 1270);
}
