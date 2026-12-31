use laravel::config::Section;

/// Reverse proxies whose `X-Forwarded-For` the application believes (PLAN-01 §5.4, §13.2).
///
/// Empty (the default) trusts no one: forwarded headers from any caller are dropped and
/// `request.ip()` is the direct peer, which is right for local development. On the server, Nginx
/// on the same machine proxies to `127.0.0.1:8000`, so `TRUSTED_PROXIES=127.0.0.1` makes the
/// per-IP rate limits, the Admin login throttle and the audit IP use the client's address.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// Comma separated IP addresses or networks (`127.0.0.1`, `10.0.0.0/8`). `*` trusts whatever
    /// calls the application, so only use it when port 8000 cannot be reached except via Nginx.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
