//! Observe the passive VM status stream only while its dashboard needs it.
//! A stream failure must not turn render invalidation into a reconnect clock.

use std::time::Duration;

use marsa_client::{
    ClientError,
    api::{VmStatsRequest, VmStatsSample},
    runtime::{Receiver, Task, delay, queue},
};

use super::Services;

/// Only capacity and pressure consume VM samples. Keep timestamps, CPU
/// and network counters out of the UI invalidation path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VmUsage {
    pub(crate) memory_used_bytes: u64,
    pub(crate) memory_total_bytes: u64,
    pub(crate) disk_used_bytes: u64,
    pub(crate) disk_total_bytes: u64,
}

impl From<VmStatsSample> for VmUsage {
    fn from(sample: VmStatsSample) -> Self {
        Self {
            memory_used_bytes: sample.memory_used_bytes,
            memory_total_bytes: sample.memory_total_bytes,
            disk_used_bytes: sample.disk_used_bytes,
            disk_total_bytes: sample.disk_total_bytes,
        }
    }
}

pub(crate) struct VmStats {
    samples: Receiver<Option<VmUsage>>,
    _worker: Task,
}

impl VmStats {
    /// Stream end retires the observation. A missing sample clears stale UI.
    pub(crate) async fn next(&mut self) -> Option<Option<VmUsage>> {
        self.samples.next().await
    }
}

impl Services {
    pub(crate) fn watch_vm(&self) -> VmStats {
        let endpoint = self.session.backend.daemon.clone();
        let (publish, samples) = queue(1);
        let worker = self.session.runtime.spawn(async move {
            let mut previous = None;
            let mut retry = Duration::from_secs(5);
            loop {
                let result = async {
                    let client = endpoint.connect().await?;
                    let response = client.stats().vm_stats(VmStatsRequest {}).await?;
                    let mut feed = response.into_inner();
                    while let Some(sample) = feed.message().await? {
                        retry = Duration::from_secs(5);
                        let usage = VmUsage::from(sample);
                        if previous != Some(usage) {
                            if !publish.send(Some(usage)).await {
                                break;
                            }
                            previous = Some(usage);
                        }
                    }
                    Ok::<_, ClientError>(())
                }
                .await;
                if previous.take().is_some() && !publish.send(None).await {
                    return;
                }
                if result.is_err_and(|error| error.is_unimplemented()) {
                    return;
                }
                delay(retry).await;
                retry = (retry * 2).min(Duration::from_secs(60));
            }
        });
        VmStats {
            samples,
            _worker: worker,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redraw_only_for_capacity_or_pressure_inputs() {
        let base = VmStatsSample::default();
        let usage = VmUsage::from(base);
        assert_eq!(
            usage,
            VmUsage::from(VmStatsSample {
                cpu_busy_nanos: 7,
                observed_at_unix_millis: 1,
                network_rx_bytes: 2,
                network_tx_bytes: 3,
                ..base
            })
        );
        for changed in [
            VmStatsSample {
                memory_used_bytes: 1,
                ..base
            },
            VmStatsSample {
                memory_total_bytes: 1,
                ..base
            },
            VmStatsSample {
                disk_used_bytes: 1,
                ..base
            },
            VmStatsSample {
                disk_total_bytes: 1,
                ..base
            },
        ] {
            assert_ne!(usage, VmUsage::from(changed));
        }
    }
}
