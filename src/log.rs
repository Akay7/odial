//! The log. `platform::log` decides where it goes.

use tracing::Subscriber;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;

/// What the user wants to see: `ODIAL_LOG`, or what matters to everybody.
pub fn filter() -> EnvFilter {
    EnvFilter::try_from_env("ODIAL_LOG").unwrap_or_else(|_| "odial=info".into())
}

/// Writes what `filter` selects to `writer`.
///
/// Any program can start an installed odial and read its log, but must not learn the touches
/// that way. They are logged at trace level, which `hide_touches` leaves out.
pub fn subscriber<W>(filter: EnvFilter, hide_touches: bool, writer: W) -> impl Subscriber
where
    W: for<'writer> MakeWriter<'writer> + Send + Sync + 'static,
{
    let most = if hide_touches { LevelFilter::DEBUG } else { LevelFilter::TRACE };
    let format = tracing_subscriber::fmt();
    // There, the log also goes into files.
    #[cfg(target_os = "windows")]
    let format = format.with_ansi(false);
    format
        .with_env_filter(filter)
        .with_writer(writer)
        // Reporting that the writer is closed would panic, and skip the cleanup.
        .log_internal_errors(false)
        .finish()
        .with(most)
}
