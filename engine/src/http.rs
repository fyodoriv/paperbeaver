//! One plain GET of a public page through the system `curl`: no TLS crate, and
//! HTTPS only, also after a redirect. Nothing private is ever sent.

use std::io::Write;
use std::process::{Command, Stdio};

pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Response {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// A curl config string: double quotes, with `\` and `"` escaped.
fn quoted(text: &str) -> String {
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    format!("\"{}\"", clean.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The `curl` the live page check starts: on a Mac, the system's own, never one picked by
/// PATH. Only a test folder may put a fake first.
pub fn curl_program() -> &'static str {
    if cfg!(target_os = "macos") && !crate::paperwork::vault::test_home() {
        "/usr/bin/curl"
    } else {
        "curl"
    }
}

pub fn get(url: &str, headers: &[(String, String)], timeout: u32) -> Result<Response, String> {
    let mut cfg = format!("url = {}\n", quoted(url));
    for (k, v) in headers {
        cfg.push_str(&format!("header = {}\n", quoted(&format!("{k}: {v}"))));
    }
    let out = Command::new(curl_program())
        .args(["-sSL", "--proto", "=https", "--proto-redir", "=https"])
        .args(["--max-filesize", "50M", "--max-time", &timeout.to_string()])
        .args(["-K", "-", "--write-out", "%{stderr}\n%{http_code}\n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child
                .stdin
                .take()
                .expect("piped stdin")
                .write_all(cfg.as_bytes())?;
            child.wait_with_output()
        })
        .map_err(|e| format!("network error: {e}"))?;
    let err = String::from_utf8_lossy(&out.stderr);
    let status: u16 = err
        .lines()
        .rev()
        .find_map(|l| l.trim().parse().ok())
        .unwrap_or(0);
    if !out.status.success() || status == 0 {
        let why = err
            .lines()
            .find(|l| l.starts_with("curl:"))
            .unwrap_or("no reply");
        return Err(format!(
            "network error: {}",
            why.trim_start_matches("curl: ")
        ));
    }
    Ok(Response {
        status,
        body: out.stdout,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn config_values_cannot_break_out_of_their_quotes() {
        assert_eq!(super::quoted("a\"b\\c\nurl = x"), "\"a\\\"b\\\\curl = x\"");
    }
}
