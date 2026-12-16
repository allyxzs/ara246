//! ARA 246 — Newsletters Pessoais (CLI + servidor local 127.0.0.1:2460).

use ara246::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 246 · Newsletters Pessoais — cartas regulares para uma audiência fiel.

Uso:
  ara246 demo                     demonstração offline (JSON)
  ara246 analisar <arquivo.json>  cadência, abertura e seções (JSON)
  ara246 grafico [saida.svg]      gráfico de abertura por edição
  ara246 serve                    página em 127.0.0.1:2460
  ara246 --version                versão

Nenhum e-mail é enviado. Segredos sempre mascarados (•••).
";

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("").to_string();
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (
        linha.next().unwrap_or(""),
        linha.next().unwrap_or(""),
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
                "{{\"ok\":true,\"agente\":\"ara246\",\"porta\":{}}}",
                nucleo::PORTA
            ),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo().para_json(),
        ),
        ("POST", "/api/analisar") => {
            match json::parse(&corpo).and_then(|v| nucleo::analisar(&v)) {
                Ok(r) => responder(
                    &mut fluxo,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &r.para_json(),
                ),
                Err(e) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", json::texto(&e)),
                ),
            }
        }
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn serve() -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", nucleo::PORTA))
        .map_err(|e| format!("não abri 127.0.0.1:{}: {e}", nucleo::PORTA))?;
    println!(
        "ARA 246 em http://127.0.0.1:{} (Ctrl+C para parar)",
        nucleo::PORTA
    );
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("ajuda");
    let resultado: Result<(), String> = match comando {
        "ajuda" | "-h" | "--help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" => {
            println!("ara246 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo().para_json());
            Ok(())
        }
        "analisar" => match args.get(1) {
            Some(caminho) => std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|conteudo| json::parse(&conteudo))
                .and_then(|v| nucleo::analisar(&v))
                .map(|r| println!("{}", r.para_json())),
            None => Err("uso: ara246 analisar <arquivo.json>".to_string()),
        },
        "grafico" => {
            let destino = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            std::fs::write(destino, grafico::grafico_svg(None))
                .map(|_| println!("gráfico gravado em {destino}"))
                .map_err(|e| format!("não gravei {destino}: {e}"))
        }
        "serve" => serve(),
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
