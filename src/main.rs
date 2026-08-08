use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const HOST: &str = "0.0.0.0";
const PORT: u16 = 8087;
const STATIC_HTML: &str = include_str!("index.html");

fn main() {
    let listener = TcpListener::bind(format!("{}:{}", HOST, PORT)).unwrap();
    println!("📚 Learn Rust 已启动: http://localhost:{}", PORT);
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        thread::spawn(|| handle_connection(stream));
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buf = [0u8; 65536];
    let n = stream.read(&mut buf).unwrap_or(0);
    if n == 0 { return; }
    let raw = String::from_utf8_lossy(&buf[..n]);
    let first_line = raw.lines().next().unwrap_or("");
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 2 { return; }
    let method = parts[0];
    let path = parts[1].split('?').next().unwrap_or("/");

    // CORS
    let cors = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type";

    if method == "OPTIONS" {
        let resp = format!("HTTP/1.1 200 OK\r\n{}\r\nContent-Length: 0\r\n\r\n", cors);
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    if method == "GET" && (path == "/" || path == "/index.html") {
        let body = STATIC_HTML.as_bytes();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.write_all(body);
        return;
    }

    if method == "GET" && path == "/health" {
        let body = b"{\"status\":\"ok\"}";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.write_all(body);
        return;
    }

    if method == "POST" && path == "/api/run" {
        // 解析 body
        let body_start = raw.find("\r\n\r\n").unwrap_or(raw.len());
        let body = &raw[body_start + 4..];
        // 简单 JSON 解析提取 code 字段
        let code = extract_json_string_field(body, "code");
        if code.is_empty() {
            let resp = format!("HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\n{}\r\nContent-Length: 0\r\n\r\n", cors);
            let _ = stream.write_all(resp.as_bytes());
            return;
        }
        let result = run_rust_code(&code);
        let json = format!(r#"{{"success":{},"output":{},"error":{},"stdout":{},"stderr":{},"compile_time_ms":{}}}"#,
            result.success,
            json_escape(&result.combined_output),
            json_escape(&result.error),
            json_escape(&result.stdout),
            json_escape(&result.stderr),
            result.compile_time_ms,
        );
        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\n{}\r\nContent-Length: {}\r\n\r\n", cors, json.len());
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.write_all(json.as_bytes());
        return;
    }

    // 404
    let body = b"Not Found";
    let resp = format!("HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\n{}\r\nContent-Length: {}\r\n\r\n", cors, body.len());
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.write_all(body);
}

struct RunResult {
    success: bool,
    stdout: String,
    stderr: String,
    error: String,
    combined_output: String,
    compile_time_ms: u64,
}

fn run_rust_code(code: &str) -> RunResult {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let session_id = format!("run_{}", timestamp);
    let work_dir = format!("/tmp/{}", session_id);
    let src_file = format!("{}/main.rs", work_dir);

    // 创建工作目录
    let _ = std::fs::create_dir_all(&work_dir);

    // 写入源码
    if std::fs::write(&src_file, code).is_err() {
        return RunResult {
            success: false,
            stdout: String::new(),
            stderr: String::new(),
            error: "无法写入临时文件".to_string(),
            combined_output: "错误: 无法写入临时文件".to_string(),
            compile_time_ms: 0,
        };
    }

    // 编译
    let compile_start = SystemTime::now();
    let compile_result = Command::new("rustc")
        .arg("-O")
        .arg("-o")
        .arg(format!("{}/program", work_dir))
        .arg(&src_file)
        .output();
    let compile_time_ms = SystemTime::now()
        .duration_since(compile_start)
        .unwrap()
        .as_millis() as u64;

    let compile_result = match compile_result {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&work_dir);
            return RunResult {
                success: false,
                stdout: String::new(),
                stderr: e.to_string(),
                error: "rustc 编译器未找到".to_string(),
                combined_output: format!("错误: rustc 编译器未找到: {}", e),
                compile_time_ms: 0,
            };
        }
    };

    if !compile_result.status.success() {
        let stderr = String::from_utf8_lossy(&compile_result.stderr).to_string();
        let _ = std::fs::remove_dir_all(&work_dir);
        return RunResult {
            success: false,
            stdout: String::new(),
            stderr: stderr.clone(),
            error: "编译失败".to_string(),
            combined_output: format!("❌ 编译失败 ({}ms):\n\n{}", compile_time_ms, stderr),
            compile_time_ms,
        };
    }

    // 运行
    let program_path = format!("{}/program", work_dir);
    let run_result = Command::new(&program_path)
        .output();

    // 清理
    let _ = std::fs::remove_dir_all(&work_dir);

    let run_result = match run_result {
        Ok(r) => r,
        Err(e) => {
            return RunResult {
                success: false,
                stdout: String::new(),
                stderr: e.to_string(),
                error: "程序运行失败".to_string(),
                combined_output: format!("❌ 运行失败: {}", e),
                compile_time_ms,
            };
        }
    };

    let stdout = String::from_utf8_lossy(&run_result.stdout).to_string();
    let stderr = String::from_utf8_lossy(&run_result.stderr).to_string();
    let stdout_display = if stdout.is_empty() { "(无输出)".to_string() } else { stdout.clone() };
    let stderr_display = if stderr.is_empty() { String::new() } else { format!("\n⚠️ stderr:\n{}", stderr) };
    let combined = format!("✅ 编译成功 ({}ms)\n\n📊 程序输出:\n{}\n{}", compile_time_ms, stdout_display, stderr_display);

    RunResult {
        success: true,
        stdout,
        stderr,
        error: String::new(),
        combined_output: combined,
        compile_time_ms,
    }
}

fn extract_json_string_field(json: &str, field: &str) -> String {
    let pattern = format!("\"{}\":\"", field);
    if let Some(start) = json.find(&pattern) {
        let start = start + pattern.len();
        let mut result = String::new();
        let mut chars = json[start..].chars().peekable();
        let mut escaped = false;
        while let Some(c) = chars.next() {
            if escaped {
                match c {
                    'n' => result.push('\n'),
                    't' => result.push('\t'),
                    'r' => result.push('\r'),
                    '"' => result.push('"'),
                    '\\' => result.push('\\'),
                    '/' => result.push('/'),
                    _ => { result.push('\\'); result.push(c); }
                }
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                break;
            } else {
                result.push(c);
            }
        }
        return result;
    }
    String::new()
}

fn json_escape(s: &str) -> String {
    let mut result = String::new();
    for c in s.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                result.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => result.push(c),
        }
    }
    format!("\"{}\"", result)
}
