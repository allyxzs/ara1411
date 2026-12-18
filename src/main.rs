use std::io::{Read, Write};
use std::net::TcpListener;

use ara1411::grafico::grafico_svg;
use ara1411::json;
use ara1411::nucleo::{demo_input_json, plan_json};
use ara1411::web::PAGINA;

const PORTA: u16 = 14110;

fn pretty(json_text: &str) -> String {
    // Light pretty-printer for CLI output (input is our own compact JSON).
    let mut out = String::new();
    let mut indent = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    for c in json_text.chars() {
        if in_str {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                out.push(c);
            }
            '{' | '[' => {
                indent += 1;
                out.push(c);
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
            }
            '}' | ']' => {
                indent = indent.saturating_sub(1);
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
                out.push(c);
            }
            ',' => {
                out.push(c);
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
            }
            ':' => out.push_str(": "),
            c if c.is_whitespace() => {}
            c => out.push(c),
        }
    }
    out
}

fn plan_from_text(text: &str) -> Result<String, String> {
    let value = json::parse(text)?;
    plan_json(&value)
}

fn respond(stream: &mut std::net::TcpStream, status: &str, content_type: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
}

fn serve() -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).map_err(|e| e.to_string())?;
    println!("ARA 1411 Rocket Launch Diary at http://127.0.0.1:{PORTA}");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = request.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA),
            ("GET", "/api/health") => respond(
                &mut stream,
                "200 OK",
                "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1411\",\"porta\":{PORTA}}}"),
            ),
            ("GET", "/api/demo") => match plan_from_text(demo_input_json()) {
                Ok(out) => respond(&mut stream, "200 OK", "application/json", &out),
                Err(e) => respond(&mut stream, "500 Internal Server Error", "application/json",
                                     &format!("{{\"error\":\"{}\"}}", json::escape(&e))),
            },
            ("POST", "/api/plan") => match plan_from_text(body) {
                Ok(out) => respond(&mut stream, "200 OK", "application/json", &out),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                                     &format!("{{\"error\":\"{}\"}}", json::escape(&e))),
            },
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut lang = "en".to_string();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() {
            lang = raw[i + 1].clone();
            i += 2;
            continue;
        }
        args.push(raw[i].clone());
        i += 1;
    }
    if !["en", "pt", "es"].contains(&lang.as_str()) {
        eprintln!("invalid --lang, use en|pt|es");
        std::process::exit(2);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1411 1.0.0"),
            "demo" => println!("{}", pretty(&plan_from_text(demo_input_json())?)),
            "plan" => {
                let path = args.get(1).ok_or("usage: ara1411 plan exemplo/lancamentos.json")?;
                let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                println!("{}", pretty(&plan_from_text(&text)?));
            }
            "grafico" => {
                let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(out, grafico_svg()).map_err(|e| e.to_string())?;
                println!("wrote {out}");
            }
            "serve" => serve()?,
            _ => {
                eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
                std::process::exit(2);
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
