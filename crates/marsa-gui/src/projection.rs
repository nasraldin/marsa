//! Transient indexes scoped to one Docker endpoint or one log subscription.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::Arc,
};

fn image_key(id: &str) -> &str {
    id.strip_prefix("sha256:").unwrap_or(id)
}

/// Build reverse references once, preserving the container iteration order.
#[derive(Default)]
pub(crate) struct ImageUsers<'a> {
    names: BTreeMap<&'a str, Vec<String>>,
    references: BTreeSet<(&'a str, &'a str)>,
}

impl<'a> ImageUsers<'a> {
    pub(crate) fn insert(&mut self, id: &'a str, reference: &'a str, name: String) {
        let id = image_key(id);
        self.names.entry(id).or_default().push(name);
        self.references.insert((id, reference));
    }

    pub(crate) fn names(&self, id: &str) -> Vec<String> {
        self.names.get(image_key(id)).cloned().unwrap_or_default()
    }

    pub(crate) fn uses(&self, id: &str, tag: &str) -> bool {
        let id = image_key(id);
        self.references.contains(&(id, tag))
            || tag
                .strip_prefix("docker.io/")
                .is_some_and(|t| self.references.contains(&(id, t)))
            || self.references.contains(&(id, &format!("docker.io/{tag}")))
    }
}

/// Rebase retained matches after eviction. Search only the new suffix. An
/// unrelated snapshot or a filter change (empty previous snapshot) starts over.
pub(crate) fn rolling_matches<T>(
    rows: &VecDeque<Arc<T>>,
    previous: &VecDeque<Arc<T>>,
    matched: &[usize],
    sequence: impl Fn(&T) -> u64,
    mut accepts: impl FnMut(&T) -> bool,
) -> Vec<usize> {
    let offset = rows
        .front()
        .zip(previous.front())
        .and_then(|(first, old)| {
            let offset = usize::try_from(sequence(first).wrapping_sub(sequence(old))).ok()?;
            let overlap = previous.len().checked_sub(offset)?;
            (overlap > 0
                && overlap <= rows.len()
                && Arc::ptr_eq(first, &previous[offset])
                && Arc::ptr_eq(&rows[overlap - 1], previous.back()?))
            .then_some(offset)
        })
        .unwrap_or(previous.len());
    let mut output: Vec<_> = matched
        .iter()
        .filter_map(|i| i.checked_sub(offset))
        .collect();
    for (index, row) in rows.iter().enumerate().skip(previous.len() - offset) {
        if accepts(row) {
            output.push(index);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_thousand_images_and_containers_stay_endpoint_scoped() {
        let rows: Vec<_> = (0..10_000)
            .map(|i| (format!("sha256:{i}"), format!("docker.io/app:{i}")))
            .collect();
        let mut users = ImageUsers::default();
        for (id, tag) in &rows {
            users.insert(id, tag, id.clone());
        }
        for i in 0..10_000 {
            let id = i.to_string();
            assert_eq!(users.names(&id), [format!("sha256:{i}")]);
            assert!(users.uses(&id, &format!("app:{i}")));
            assert!(!users.uses(&id, &format!("app:{}", i + 1)));
        }
        let mut other = ImageUsers::default();
        other.insert("1", "app:v2", "other".into());
        assert!(other.uses("sha256:1", "docker.io/app:v2"));
        assert!(!users.uses("1", "app:v2"));
    }

    #[test]
    fn rolling_search_checks_each_arriving_line_once() {
        let mut rows = VecDeque::new();
        let mut found = vec![];
        let mut checks = 0;
        for batch in 0..1_000_u64 {
            let previous = rows.clone();
            rows.extend((batch * 100..batch * 100 + 100).map(Arc::new));
            rows.drain(..rows.len().saturating_sub(8_000));
            found = rolling_matches(
                &rows,
                &previous,
                &found,
                |n| *n,
                |n| {
                    checks += 1;
                    n % 17 == 0
                },
            );
            let expected: Vec<_> = rows
                .iter()
                .enumerate()
                .filter_map(|(i, n)| (**n % 17 == 0).then_some(i))
                .collect();
            assert_eq!(found, expected);
        }
        assert_eq!(checks, 100_000);
        let reset = VecDeque::from([Arc::new(92_000)]);
        assert_eq!(
            rolling_matches(&reset, &rows, &found, |n| *n, |_| true),
            [0]
        );
    }
}
