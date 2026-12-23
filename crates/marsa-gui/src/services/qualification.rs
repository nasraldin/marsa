//! Drive the real bounded producer and delivery queues from a paced synthetic source.

use super::*;
use marsa_client::docker::LogSource;
use std::time::Instant;

struct Source {
    start: Instant,
    rate: usize,
    next: usize,
    stride: usize,
}

impl Feed<LogLine> for Source {
    async fn pull(&mut self) -> Result<Option<LogLine>, ServiceError> {
        let index = self.next;
        if index >= self.rate {
            return Ok(None);
        }
        let due = self.start + Duration::from_secs_f64(index as f64 / self.rate as f64);
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            delay(wait).await;
        }
        self.next += self.stride;
        let (source, level) = if index.is_multiple_of(17) {
            (LogSource::Stderr, "ERROR")
        } else {
            (LogSource::Stdout, "INFO")
        };
        Ok(Some(LogLine {
            source,
            text: format!("\x1b[31m{level}\x1b[0m result {index} مرحبا"),
            timestamp: None,
        }))
    }
}

pub(crate) fn stream(
    runtime: &Background,
    start: Instant,
    rate: usize,
    next: usize,
    stride: usize,
) -> Batches<LogLine> {
    log_batches(runtime, async move {
        Ok(Source {
            start,
            rate,
            next,
            stride,
        })
    })
}
