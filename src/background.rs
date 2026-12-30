//! Connections the player makes that nobody asked for at that moment: each
//! is a line in the log - host and purpose, the time is the log's own -
//! and nothing else of it: no path, no query (a redirect's carries a token),
//! no title, no file name.
//!
//! There are two: the update check with its automatic download (asked for
//! first: src/update_ui.rs), and a radio the user started connecting again.

/// The host of a URL, without user, port, path and query.
pub fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let at = authority.rsplit('@').next().unwrap_or("");
    match at.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => at,
    }
}

/// A line in the log: what for, where to, what became of it.
pub fn log(purpose: &str, host: &str, what: &str) {
    log::info!(target: "axross_amp::background", "{purpose}: {host}: {what}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_host_alone() {
        for (url, host) in [
            ("https://api.github.com/repos/x?token=s", "api.github.com"),
            (
                "http://user:pw@radio.example:8000/live.mp3",
                "radio.example",
            ),
            ("https://[::1]:8000/a", "[::1]"),
            ("radio.example", "radio.example"),
        ] {
            assert_eq!(super::host(url), host, "{url}");
        }
    }
}
