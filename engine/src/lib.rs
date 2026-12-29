//! paperbeaver: a private helper for Canadian paperwork. The engine keeps the
//! owner's answers sealed on this Mac and prints only redacted output.

pub mod app;
pub mod http;
pub mod paperwork;
pub mod paths;
pub mod processes;

/// The local evidence page follows the system theme and loads nothing.
pub(crate) const REPORT_THEME: &str = concat!(
    r#"<meta name="color-scheme" content="light dark"><style>"#,
    include_str!("../assets/report.css"),
    "a { color: var(--accent); } :focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }</style>"
);
