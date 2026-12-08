//! Multi-key pools per provider: priority order, cooldowns after a failed turn, and whether to
//! continue on the next key or wait for one to recover.
//!
//! The pool is pure. It never reads, stores or logs key material: callers keep the keys in the OS
//! keychain and give the pool only slot ids, so a bug here can't leak a secret. The turn itself is
//! retried by the agent loop with the same messages, so moving to another key loses nothing.

use crate::failure::{FailureKind, TurnFailure};
use std::time::{Duration, Instant};

/// The longest one key waits before it is tried again, matching the turn retry ceiling.
const MAX_COOLDOWN: Duration = Duration::from_secs(15 * 60);
/// The first wait after a failure the provider gave no hint for.
const BASE_BACKOFF: Duration = Duration::from_secs(2);
/// A failed key is never retried in the same instant, even if the provider sent `retry_after: 0`.
const MIN_COOLDOWN: Duration = Duration::from_secs(1);

/// A key's position in a provider's priority order. The key material stays in the keychain; this
/// id only names the slot the person arranged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotId(pub u32);

#[derive(Clone, Debug)]
struct Slot {
    id: SlotId,
    /// When this key may be tried again; `None` means now.
    ready_at: Option<Instant>,
    /// Consecutive failures while cooling, for exponential backoff.
    failures: u32,
    /// A key the provider rejected as invalid. Only the person can make it usable again.
    disabled: bool,
}

/// What to do next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Use this slot now (an index into the pool the caller built).
    Key(usize),
    /// Every usable key is cooling down; the earliest is ready after `after`.
    Wait { after: Duration },
    /// Another key cannot help: the request or the setup itself is wrong.
    Stop,
    /// Every key is disabled. Only the person can fix this by adding or re-enabling a key.
    Exhausted,
}

/// The keys of one provider, in the person's priority order.
#[derive(Clone, Debug, Default)]
pub struct KeyPool {
    slots: Vec<Slot>,
}

impl KeyPool {
    /// A pool in priority order. A repeated id keeps its first position, so a duplicated key can't
    /// be tried twice in one turn.
    pub fn new(ids: impl IntoIterator<Item = SlotId>) -> Self {
        let mut seen = std::collections::BTreeSet::new();
        let slots = ids.into_iter().filter(|id| seen.insert(*id)).map(|id| Slot { id, ready_at: None, failures: 0, disabled: false }).collect();
        Self { slots }
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// The key stored for a slot, when the caller remembered the order.
    pub fn id(&self, index: usize) -> Option<SlotId> {
        self.slots.get(index).map(|s| s.id)
    }

    /// Where a slot sits in the priority order.
    pub fn index_of(&self, id: SlotId) -> Option<usize> {
        self.slots.iter().position(|s| s.id == id)
    }

    /// The best key right now: the first in priority order that is enabled and ready.
    pub fn best(&self, now: Instant) -> Option<usize> {
        self.slots.iter().position(|s| !s.disabled && s.ready_at.is_none_or(|at| at <= now))
    }

    /// The first thing to do: use a key, wait for the earliest one to recover, or stop.
    pub fn start(&self, now: Instant) -> Next {
        match self.best(now) {
            Some(index) => Next::Key(index),
            None => self.wait_or_exhausted(now),
        }
    }

    fn wait_or_exhausted(&self, now: Instant) -> Next {
        let earliest = self.slots.iter().filter(|s| !s.disabled).filter_map(|s| s.ready_at).min();
        match earliest {
            Some(at) => Next::Wait { after: at.saturating_duration_since(now).max(MIN_COOLDOWN) },
            None => Next::Exhausted,
        }
    }

    /// The key answered: clear its backoff so it is preferred again as soon as it can be.
    pub fn record_success(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index) {
            slot.failures = 0;
            slot.ready_at = None;
        }
    }

    /// The key failed. Decide whether another key may succeed where it did not.
    pub fn record_failure(&mut self, index: usize, failure: TurnFailure, now: Instant) -> Next {
        let Some(slot) = self.slots.get_mut(index) else {
            return self.start(now);
        };
        match failure.kind {
            // The request or this computer is wrong, so every key would fail the same way.
            FailureKind::Configuration | FailureKind::MissingProgram | FailureKind::ToolsUnavailable => return Next::Stop,
            // A rejected key stays out of rotation until the person replaces it.
            FailureKind::Authentication => {
                slot.disabled = true;
                slot.ready_at = None;
            }
            FailureKind::Billing | FailureKind::UsageLimit | FailureKind::RateLimited => {
                slot.failures = slot.failures.saturating_add(1);
                let wait = failure.retry_after_secs.map(Duration::from_secs).unwrap_or_else(|| backoff(slot.failures));
                slot.ready_at = Some(now + wait.clamp(MIN_COOLDOWN, MAX_COOLDOWN));
            }
            FailureKind::Transient | FailureKind::Unknown => {
                slot.failures = slot.failures.saturating_add(1);
                slot.ready_at = Some(now + backoff(slot.failures).clamp(MIN_COOLDOWN, MAX_COOLDOWN));
            }
        }
        self.start(now)
    }

    /// The person removed this key, or its provider turned it off.
    pub fn disable(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index) {
            slot.disabled = true;
            slot.ready_at = None;
        }
    }

    /// The person added the key back or edited it: it joins the rotation again.
    pub fn enable(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index) {
            slot.disabled = false;
            slot.failures = 0;
            slot.ready_at = None;
        }
    }
}

fn backoff(failures: u32) -> Duration {
    let shift = failures.saturating_sub(1).min(20);
    let secs = BASE_BACKOFF.as_secs().saturating_mul(1u64 << shift);
    Duration::from_secs(secs).min(MAX_COOLDOWN)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool(n: u32) -> KeyPool {
        KeyPool::new((0..n).map(SlotId))
    }

    fn limited(secs: u64) -> TurnFailure {
        TurnFailure { kind: FailureKind::RateLimited, retry_after_secs: Some(secs) }
    }

    #[test]
    fn a_rate_limited_key_moves_to_the_next_one() {
        let mut keys = pool(2);
        let now = Instant::now();
        assert_eq!(keys.record_failure(0, limited(30), now), Next::Key(1));
        assert_eq!(keys.best(now), Some(1));
    }

    #[test]
    fn a_quota_failure_cools_the_key_down_and_then_comes_back() {
        let mut keys = pool(2);
        let now = Instant::now();
        let out = keys.record_failure(0, TurnFailure::new(FailureKind::Billing), now);
        assert_eq!(out, Next::Key(1));
        assert_eq!(keys.best(now), Some(1), "the healthy key is used meanwhile");
        assert_eq!(keys.best(now + Duration::from_secs(3)), Some(0), "then the preferred key returns");
    }

    #[test]
    fn one_key_backs_off_instead_of_spinning() {
        let mut keys = pool(1);
        let now = Instant::now();
        let next = keys.record_failure(0, TurnFailure::new(FailureKind::Transient), now);
        assert!(matches!(next, Next::Wait { after } if after >= Duration::from_secs(1)), "a failed key is not retried at once: {next:?}");
    }

    #[test]
    fn all_keys_down_waits_for_the_earliest() {
        let mut keys = pool(2);
        let now = Instant::now();
        keys.record_failure(0, limited(30), now);
        assert_eq!(keys.record_failure(1, limited(10), now), Next::Wait { after: Duration::from_secs(10) });
    }

    #[test]
    fn a_recovered_preferred_key_is_used_again() {
        let mut keys = pool(2);
        let now = Instant::now();
        keys.record_failure(0, limited(10), now);
        assert_eq!(keys.best(now + Duration::from_secs(9)), Some(1));
        assert_eq!(keys.best(now + Duration::from_secs(10)), Some(0));
    }

    #[test]
    fn a_rejected_key_is_not_tried_again_by_itself() {
        let mut keys = pool(2);
        let now = Instant::now();
        assert_eq!(keys.record_failure(0, TurnFailure::new(FailureKind::Authentication), now), Next::Key(1));
        keys.record_failure(1, TurnFailure::new(FailureKind::Authentication), now);
        assert_eq!(keys.start(now + Duration::from_secs(3600)), Next::Exhausted);
    }

    #[test]
    fn a_configuration_failure_stops_instead_of_using_another_key() {
        let mut keys = pool(2);
        let now = Instant::now();
        assert_eq!(keys.record_failure(0, TurnFailure::new(FailureKind::Configuration), now), Next::Stop);
        assert_eq!(keys.best(now), Some(0), "a request that can't succeed must not spend another key");
    }

    #[test]
    fn success_clears_a_backoff() {
        let mut keys = pool(1);
        let now = Instant::now();
        keys.record_failure(0, TurnFailure::new(FailureKind::Transient), now);
        assert_eq!(keys.best(now), None);
        keys.record_success(0);
        assert_eq!(keys.best(now), Some(0));
    }

    #[test]
    fn a_removed_key_leaves_the_rotation_and_comes_back_when_enabled() {
        let mut keys = pool(2);
        let now = Instant::now();
        keys.disable(0);
        assert_eq!(keys.best(now), Some(1));
        keys.enable(0);
        assert_eq!(keys.best(now), Some(0));
    }

    #[test]
    fn duplicates_keep_the_first_position() {
        let keys = KeyPool::new([SlotId(7), SlotId(2), SlotId(7)]);
        assert_eq!(keys.len(), 2);
        assert_eq!(keys.id(0), Some(SlotId(7)));
        assert_eq!(keys.id(1), Some(SlotId(2)));
    }

    #[test]
    fn an_empty_pool_is_exhausted() {
        let keys = KeyPool::new([]);
        assert!(keys.is_empty());
        assert_eq!(keys.start(Instant::now()), Next::Exhausted);
    }
}
