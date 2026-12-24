//! Durable Docker overview snapshots for fast owner reads (D-034).

use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use marsa_proto::host::v1::DockerOverviewSection;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub(super) const CACHE_SECTION_LIMIT: usize = 2 * 1024 * 1024;

// Six 2 MiB byte arrays need at most 48 MiB plus keys in compact JSON.
// A larger legacy checkpoint can be rebuilt from the running engine.
const CHECKPOINT_LIMIT: u64 = 64 * 1024 * 1024;

/// Sections the daemon may retain between Docker round-trips.
const CACHEABLE: &[DockerOverviewSection] = &[
    DockerOverviewSection::Containers,
    DockerOverviewSection::Images,
    DockerOverviewSection::Volumes,
    DockerOverviewSection::Networks,
    DockerOverviewSection::Disk,
    DockerOverviewSection::Version,
];

/// One cached overview section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CachedSection {
    pub(crate) json: Vec<u8>,
    pub(crate) observed_at_unix_millis: i64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct StoreFile {
    sections: BTreeMap<String, Arc<CachedSection>>,
    #[serde(skip)]
    dirty: bool,
}

/// File-backed inventory cache owned by `marsad`.
pub(crate) struct InventoryCache {
    path: PathBuf,
    state: Mutex<StoreFile>,
    writer: Arc<tokio::sync::Mutex<()>>,
}

#[derive(Debug, Error)]
pub(crate) enum InventoryCacheError {
    #[error("inventory cache path is not absolute")]
    RelativePath,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl InventoryCache {
    /// Open or create the cache file under the daemon state directory.
    pub(crate) fn open(path: impl Into<PathBuf>) -> Result<Self, InventoryCacheError> {
        let path = path.into();
        if !path.is_absolute() {
            return Err(InventoryCacheError::RelativePath);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let state = match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() && meta.len() <= CHECKPOINT_LIMIT => {
                use nix::fcntl::OFlag;
                use std::os::unix::fs::OpenOptionsExt;
                let file = fs::File::options()
                    .read(true)
                    .custom_flags((OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK).bits())
                    .open(&path)?;
                Self::restore(file, CHECKPOINT_LIMIT)
            }
            Ok(_) => StoreFile::default(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => StoreFile::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            path,
            state: Mutex::new(state),
            writer: Arc::default(),
        })
    }

    fn restore(file: fs::File, limit: u64) -> StoreFile {
        let mut reader = io::BufReader::new(file.take(limit + 1));
        let mut state: StoreFile = serde_json::from_reader(&mut reader).unwrap_or_default();
        if reader.get_ref().limit() == 0 {
            return StoreFile::default();
        }
        state.sections.retain(|key, section| {
            section.json.len() <= CACHE_SECTION_LIMIT
                && CACHEABLE
                    .iter()
                    .any(|&s| section_key(s).ok() == Some(key.as_str()))
        });
        state
    }

    /// Fence cancelled checkpoints before resetting the container data disk.
    pub(super) async fn clear(self: &Arc<Self>) -> io::Result<()> {
        let permit = self.writer.clone().lock_owned().await;
        let cache = self.clone();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            match fs::remove_file(&cache.path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
            *cache
                .state
                .lock()
                .map_err(|_| io::Error::other("inventory lock poisoned"))? = StoreFile::default();
            Ok(())
        })
        .await
        .map_err(io::Error::other)?
    }

    /// Sections eligible for persistence, including on-demand disk usage.
    pub(crate) fn cacheable_sections() -> &'static [DockerOverviewSection] {
        CACHEABLE
    }

    pub(crate) fn is_cacheable(section: DockerOverviewSection) -> bool {
        CACHEABLE.contains(&section)
    }

    pub(crate) fn get(
        &self,
        section: DockerOverviewSection,
    ) -> Result<Option<Arc<CachedSection>>, InventoryCacheError> {
        let key = section_key(section)?;
        let state = self
            .state
            .lock()
            .map_err(|_| io::Error::other("inventory lock poisoned"))?;
        Ok(state.sections.get(key).cloned())
    }

    /// Serialize checkpoints even when an RPC is cancelled during a file write.
    pub(super) async fn record(
        self: &Arc<Self>,
        section: DockerOverviewSection,
        json: hyper::body::Bytes,
        observed: i64,
    ) -> Result<(), InventoryCacheError> {
        let permit = self.writer.clone().lock_owned().await;
        let cache = self.clone();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            cache.put(section, &json, observed)
        })
        .await
        .map_err(io::Error::other)?
    }

    fn put(
        &self,
        section: DockerOverviewSection,
        json: &[u8],
        observed_at_unix_millis: i64,
    ) -> Result<(), InventoryCacheError> {
        let key = section_key(section)?;
        let mut state = self
            .state
            .lock()
            .map_err(|_| io::Error::other("inventory lock poisoned"))?;
        if json.len() > CACHE_SECTION_LIMIT {
            // The live list has outgrown the cache. Do not serve its old subset.
            if state.sections.remove(key).is_none() && !state.dirty {
                return Ok(());
            }
        } else if let Some(previous) = state.sections.get_mut(key)
            && previous.json == json
        {
            Arc::make_mut(previous).observed_at_unix_millis = observed_at_unix_millis;
            if !state.dirty {
                return Ok(());
            }
        } else {
            state.sections.insert(
                key.to_owned(),
                Arc::new(CachedSection {
                    json: json.to_vec(),
                    observed_at_unix_millis,
                }),
            );
        }
        // Keep the last observation available after a failed checkpoint and retry
        // on the next observation. Only the writer holds a snapshot during I/O.
        state.dirty = true;
        let snapshot = state.clone();
        drop(state);
        atomic_write(&self.path, &snapshot)?;
        self.state
            .lock()
            .map_err(|_| io::Error::other("inventory lock poisoned"))?
            .dirty = false;
        Ok(())
    }
}

fn atomic_write(path: &Path, snapshot: &StoreFile) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "cache path has no parent"))?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut output = io::BufWriter::new(temp.as_file_mut());
        serde_json::to_writer(&mut output, snapshot)?;
        output.flush()?;
    }
    temp.persist(path).map_err(|error| error.error)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn section_key(section: DockerOverviewSection) -> Result<&'static str, InventoryCacheError> {
    match section {
        DockerOverviewSection::Containers => Ok("containers"),
        DockerOverviewSection::Images => Ok("images"),
        DockerOverviewSection::Volumes => Ok("volumes"),
        DockerOverviewSection::Networks => Ok("networks"),
        DockerOverviewSection::Disk => Ok("disk"),
        DockerOverviewSection::Version => Ok("version"),
        _ => Err(InventoryCacheError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "section is not cacheable",
        ))),
    }
}

pub(crate) fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn round_trips_section_bytes_across_reopen() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("docker-inventory.json");
        let cache = InventoryCache::open(&path).unwrap();
        let payload = br#"[{"Id":"abc"}]"#;
        cache
            .put(DockerOverviewSection::Containers, payload, 42)
            .unwrap();
        drop(cache);

        let reopened = InventoryCache::open(&path).unwrap();
        let cached = reopened
            .get(DockerOverviewSection::Containers)
            .unwrap()
            .unwrap();
        assert_eq!(cached.json, payload);
        assert_eq!(cached.observed_at_unix_millis, 42);
        assert!(
            reopened
                .get(DockerOverviewSection::Images)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn rejects_container_stats() {
        let dir = tempdir().unwrap();
        let cache = InventoryCache::open(dir.path().join("cache.json")).unwrap();
        assert!(!InventoryCache::is_cacheable(
            DockerOverviewSection::ContainerStats
        ));
        assert!(
            cache
                .put(DockerOverviewSection::ContainerStats, b"{}", 1)
                .is_err()
        );
    }

    #[test]
    fn unchanged_payload_advances_memory_without_replacing_checkpoint() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("inventory.json");
        let cache = InventoryCache::open(&path).unwrap();
        let section = DockerOverviewSection::Containers;
        cache.put(section, b"[]", 1).unwrap();
        let original = fs::read(&path).unwrap();
        #[cfg(unix)]
        let pinned = fs::File::open(&path).unwrap();
        for tick in 2..=61 {
            cache.put(section, b"[]", tick).unwrap();
        }
        assert_eq!(
            cache.get(section).unwrap().unwrap().observed_at_unix_millis,
            61
        );
        assert_eq!(fs::read(&path).unwrap(), original);
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(
                pinned.metadata().unwrap().ino(),
                fs::metadata(&path).unwrap().ino()
            );
        }
        cache.put(section, b"[{}]", 62).unwrap();
        let reopened = InventoryCache::open(&path).unwrap();
        assert_eq!(reopened.get(section).unwrap(), cache.get(section).unwrap());
    }

    #[test]
    fn failed_checkpoint_retries_identical_payload() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("inventory.json");
        let cache = InventoryCache::open(&path).unwrap();
        fs::create_dir(&path).unwrap();
        let section = DockerOverviewSection::Volumes;
        assert!(cache.put(section, b"{}", 1).is_err());
        fs::remove_dir(&path).unwrap();
        cache.put(section, b"{}", 2).unwrap();
        let reopened = InventoryCache::open(&path).unwrap();
        assert_eq!(
            reopened
                .get(section)
                .unwrap()
                .unwrap()
                .observed_at_unix_millis,
            2
        );
    }

    #[tokio::test]
    async fn concurrent_sections_survive_reopen() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("inventory.json");
        let cache = Arc::new(InventoryCache::open(&path).unwrap());
        let mut writes = tokio::task::JoinSet::new();
        for &section in InventoryCache::cacheable_sections() {
            let cache = cache.clone();
            writes.spawn(async move { cache.record(section, "[]".into(), 123).await });
        }
        while let Some(outcome) = writes.join_next().await {
            outcome.unwrap().unwrap();
        }
        let reopened = InventoryCache::open(&path).unwrap();
        for &section in InventoryCache::cacheable_sections() {
            assert_eq!(
                reopened
                    .get(section)
                    .unwrap()
                    .unwrap()
                    .observed_at_unix_millis,
                123
            );
        }
    }

    #[test]
    fn larger_live_result_invalidates_a_smaller_cached_section() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("inventory.json");
        let cache = InventoryCache::open(&path).unwrap();
        let section = DockerOverviewSection::Images;
        cache.put(section, b"[]", 1).unwrap();
        cache.put(DockerOverviewSection::Version, b"{}", 1).unwrap();
        cache
            .put(section, &vec![b' '; CACHE_SECTION_LIMIT + 1], 2)
            .unwrap();
        assert!(cache.get(section).unwrap().is_none());
        let reopened = InventoryCache::open(&path).unwrap();
        assert!(reopened.get(section).unwrap().is_none());
        assert!(
            reopened
                .get(DockerOverviewSection::Version)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn reads_legacy_byte_arrays_and_keeps_snapshots_stable() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("inventory.json");
        fs::write(
            &path,
            br#"{
            "sections": {"images": {"json": [91, 93], "observed_at_unix_millis": 5}}
        }"#,
        )
        .unwrap();
        let cache = InventoryCache::open(&path).unwrap();
        let section = DockerOverviewSection::Images;
        let reader = cache.get(section).unwrap().unwrap();
        cache.put(section, b"[]", 9).unwrap();
        assert_eq!(reader.json, b"[]");
        assert_eq!(reader.observed_at_unix_millis, 5);
        assert_eq!(
            cache.get(section).unwrap().unwrap().observed_at_unix_millis,
            9
        );
        assert_eq!(
            InventoryCache::open(&path)
                .unwrap()
                .get(section)
                .unwrap()
                .unwrap()
                .observed_at_unix_millis,
            5
        );
    }

    #[test]
    fn reopen_discards_oversized_and_unknown_sections() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("inventory.json");
        let mut state = StoreFile::default();
        for (key, size) in [
            ("images", CACHE_SECTION_LIMIT + 1),
            ("containers", 2),
            ("unknown", 1),
        ] {
            state.sections.insert(
                key.to_owned(),
                Arc::new(CachedSection {
                    json: vec![0; size],
                    observed_at_unix_millis: 1,
                }),
            );
        }
        atomic_write(&path, &state).unwrap();
        let cache = InventoryCache::open(path).unwrap();
        assert!(cache.get(DockerOverviewSection::Images).unwrap().is_none());
        assert!(
            cache
                .get(DockerOverviewSection::Containers)
                .unwrap()
                .is_some()
        );
        assert_eq!(cache.state.lock().unwrap().sections.len(), 1);
    }

    #[test]
    fn reopen_skips_oversized_checkpoint_even_with_valid_json() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("inventory.json");
        fs::write(
            &path,
            br#"{"sections":{"images":{"json":[91,93],"observed_at_unix_millis":1}}}"#,
        )
        .unwrap();
        let file = fs::File::open(path).unwrap();
        let limit = file.metadata().unwrap().len() - 1;
        assert!(InventoryCache::restore(file, limit).sections.is_empty());
    }
}
