//! Credential and secret redaction for Git CLI arguments and captured output.
//!
//! Ensures URL userinfo credentials (`https://user:token@host/...`), bearer/basic
//! `Authorization` headers, and `-c http.extraHeader=...` flags never leak into
//! `OutputLog`, error messages, or `tracing` spans.

#[cfg(test)]
#[path = "../../tests/unit/redact.rs"]
mod tests;

const URL_SCHEMES: &[&str] = &[
    "https://", "http://", "ssh://", "git://", "ftps://", "ftp://",
];

/// Redacts embedded credentials from URLs and sensitive Git `-c` header arguments.
pub(super) fn redact_git_arg(arg: &str) -> String {
    let lower = arg.to_ascii_lowercase();
    if let Some(eq_idx) = arg.find('=') {
        let key = &lower[..eq_idx];
        if key.ends_with(".extraheader")
            || key == "http.extraheader"
            || key.ends_with(".password")
            || key.ends_with(".token")
        {
            return format!("{}=***", &arg[..eq_idx]);
        }
    }
    redact_text_secrets(arg)
}

/// Redacts embedded credentials from arbitrary command output or stderr text.
pub(super) fn redact_text_secrets(input: &str) -> String {
    let url_redacted = redact_urls_in_text(input);
    redact_auth_headers(&url_redacted)
}

fn redact_urls_in_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some((start, scheme)) = find_next_scheme(rest) {
        out.push_str(&rest[..start]);
        let after_scheme = &rest[start + scheme.len()..];
        let token_end = after_scheme
            .find(|c: char| c.is_whitespace() || matches!(c, '\'' | '"' | '<' | '>' | ')' | ']'))
            .unwrap_or(after_scheme.len());
        let url_body = &after_scheme[..token_end];
        out.push_str(scheme);
        out.push_str(&redact_url_authority(url_body));
        rest = &after_scheme[token_end..];
    }
    out.push_str(rest);
    out
}

fn find_next_scheme(text: &str) -> Option<(usize, &'static str)> {
    let lower = text.to_ascii_lowercase();
    URL_SCHEMES
        .iter()
        .filter_map(|&scheme| lower.find(scheme).map(|pos| (pos, scheme)))
        .min_by_key(|(pos, _)| *pos)
}

fn redact_url_authority(url_body: &str) -> String {
    let authority_end = url_body.find('/').unwrap_or(url_body.len());
    let authority = &url_body[..authority_end];
    let remainder = &url_body[authority_end..];
    let Some(at_idx) = authority.rfind('@') else {
        return url_body.to_string();
    };
    let userinfo = &authority[..at_idx];
    let host = &authority[at_idx + 1..];
    if let Some(colon_idx) = userinfo.find(':') {
        let user = &userinfo[..colon_idx];
        format!("{user}:***@{host}{remainder}")
    } else if userinfo.eq_ignore_ascii_case("git") {
        // Conventional SSH username `git@host` is not a secret.
        url_body.to_string()
    } else {
        format!("***@{host}{remainder}")
    }
}

fn redact_auth_headers(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for (idx, line) in input.split_inclusive('\n').enumerate() {
        let _ = idx;
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find("authorization:") {
            let prefix_end = pos + "authorization:".len();
            let trailing_nl = if line.ends_with("\r\n") {
                "\r\n"
            } else if line.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            out.push_str(&line[..prefix_end]);
            out.push_str(" ***");
            out.push_str(trailing_nl);
        } else {
            out.push_str(line);
        }
    }
    out
}
