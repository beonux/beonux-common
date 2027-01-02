// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shared agentic application contract for the Beonux desktop ecosystem.
//!
//! Provides zero-dependency primitives for:
//! - Effect classification (`Read`, `LocalMutate`, `ExternalSideEffect`)
//! - Untrusted-content taint quarantine and human-approval gates
//! - Monotonic optimistic concurrency (`VersionToken`)
//! - Bounded atomic undo/redo journals (`UndoJournal`)
//! - `beonux://<app>/<route>?...` deep-link URI parsing

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Classification of an action's side effects for capability gating and audit logging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectClass {
    /// Pure query with no state mutation.
    Read,
    /// Reversible mutation local to the application.
    LocalMutate,
    /// Irreversible or external action (network send, permanent delete, payment).
    ExternalSideEffect,
}

/// Trust level attached to data crossing an application boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taint {
    /// Originated from the local user or verified system state.
    Trusted,
    /// Originated from outside (pasted text, email, calendar invite, remote file).
    Untrusted,
    /// Sensitive credential or secret that must be redacted from agent snapshots.
    Secret,
}

/// Monotonic snapshot version used for optimistic concurrency control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct VersionToken(pub u64);

impl VersionToken {
    /// Return the next version token.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

/// Reason an agentic action was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyError {
    /// Caller's `expected` version no longer matches the live state version.
    StaleVersion {
        /// Version the caller observed.
        expected: VersionToken,
        /// Current live version.
        actual: VersionToken,
    },
    /// Action requires explicit human confirmation before executing.
    ApprovalRequired,
    /// Secret data cannot be read by an agent snapshot.
    SecretRedacted,
}

/// Verify optimistic concurrency before applying a mutation.
///
/// # Errors
/// Returns [`PolicyError::StaleVersion`] when `expected != actual`.
pub const fn check_version(expected: VersionToken, actual: VersionToken) -> Result<(), PolicyError> {
    if expected.0 == actual.0 {
        Ok(())
    } else {
        Err(PolicyError::StaleVersion { expected, actual })
    }
}

/// Enforce capability and taint boundaries for an action.
///
/// # Errors
/// Returns [`PolicyError::SecretRedacted`] for secret reads, or
/// [`PolicyError::ApprovalRequired`] when an external side effect lacks explicit
/// human approval (including all tainted contexts).
pub const fn authorize_action(effect: EffectClass, taint: Taint, human_approved: bool) -> Result<(), PolicyError> {
    if matches!(taint, Taint::Secret) {
        return Err(PolicyError::SecretRedacted);
    }
    match effect {
        EffectClass::Read | EffectClass::LocalMutate => Ok(()),
        EffectClass::ExternalSideEffect if human_approved => Ok(()),
        EffectClass::ExternalSideEffect => Err(PolicyError::ApprovalRequired),
    }
}

/// Structured preview returned by a `dry_run` mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DryRunDiff {
    /// Human-readable summary of the proposed change.
    pub summary: String,
    /// State representation before the change.
    pub before: String,
    /// State representation after the change.
    pub after: String,
}

/// Bounded atomic undo/redo journal with optimistic version tracking.
#[derive(Debug, Clone)]
pub struct UndoJournal<T> {
    current: T,
    version: VersionToken,
    undo: Vec<T>,
    redo: Vec<T>,
    limit: usize,
}

impl<T: Clone> UndoJournal<T> {
    /// Create a journal starting at `initial` with up to `limit` undo steps.
    #[must_use]
    pub fn new(initial: T, limit: usize) -> Self {
        Self {
            current: initial,
            version: VersionToken(0),
            undo: Vec::new(),
            redo: Vec::new(),
            limit: limit.max(1),
        }
    }

    /// Borrow the current state.
    #[must_use]
    pub const fn current(&self) -> &T {
        &self.current
    }

    /// Current monotonic version token.
    #[must_use]
    pub const fn version(&self) -> VersionToken {
        self.version
    }

    /// Commit `next` state if `expected` matches the current version.
    ///
    /// # Errors
    /// Returns [`PolicyError::StaleVersion`] when `expected` is stale.
    pub fn commit(&mut self, expected: VersionToken, next: T) -> Result<VersionToken, PolicyError> {
        check_version(expected, self.version)?;
        let previous = std::mem::replace(&mut self.current, next);
        self.undo.push(previous);
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.version = self.version.next();
        Ok(self.version)
    }

    /// Revert to the previous state, returning the new version when undo succeeded.
    pub fn undo(&mut self) -> Option<VersionToken> {
        let previous = self.undo.pop()?;
        let discarded = std::mem::replace(&mut self.current, previous);
        self.redo.push(discarded);
        self.version = self.version.next();
        Some(self.version)
    }

    /// Reapply the last undone state, returning the new version when redo succeeded.
    pub fn redo(&mut self) -> Option<VersionToken> {
        let restored = self.redo.pop()?;
        let previous = std::mem::replace(&mut self.current, restored);
        self.undo.push(previous);
        self.version = self.version.next();
        Some(self.version)
    }
}

/// Parsed `beonux://<app>/<route>?key=value` deep link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeonuxUri {
    /// Target application name (e.g. `"calculator"`).
    pub app: String,
    /// Sub-view or action route (e.g. `"convert"`).
    pub route: String,
    /// Query key/value pairs in order.
    pub query: Vec<(String, String)>,
}

impl BeonuxUri {
    /// Parse a `beonux://` URI. Returns `None` for any other scheme or malformed host/route.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let rest = raw.strip_prefix("beonux://")?;
        let (path, query_part) = rest.split_once('?').unwrap_or((rest, ""));
        let (app, route) = path.split_once('/')?;
        if app.is_empty() || route.is_empty() {
            return None;
        }
        let query = query_part
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect();
        Some(Self {
            app: app.to_owned(),
            route: route.to_owned(),
            query,
        })
    }

    /// Look up the first query value matching `key`.
    #[must_use]
    pub fn query_value(&self, key: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorization_enforces_taint_and_approval_boundaries() {
        assert_eq!(authorize_action(EffectClass::Read, Taint::Trusted, false), Ok(()));
        assert_eq!(
            authorize_action(EffectClass::LocalMutate, Taint::Untrusted, false),
            Ok(())
        );
        assert_eq!(
            authorize_action(EffectClass::ExternalSideEffect, Taint::Untrusted, false),
            Err(PolicyError::ApprovalRequired)
        );
        assert_eq!(
            authorize_action(EffectClass::ExternalSideEffect, Taint::Trusted, true),
            Ok(())
        );
        assert_eq!(
            authorize_action(EffectClass::Read, Taint::Secret, true),
            Err(PolicyError::SecretRedacted)
        );
    }

    #[test]
    fn undo_journal_enforces_versions_bounds_and_rollback() {
        let mut journal = UndoJournal::new("0".to_owned(), 2);
        assert_eq!(journal.current(), "0");
        assert_eq!(journal.undo(), None);
        assert_eq!(journal.redo(), None);

        let v1 = journal.commit(VersionToken(0), "1".to_owned()).unwrap();
        assert_eq!(
            journal.commit(VersionToken(0), "stale".to_owned()),
            Err(PolicyError::StaleVersion {
                expected: VersionToken(0),
                actual: v1
            })
        );
        let v2 = journal.commit(v1, "2".to_owned()).unwrap();
        let v3 = journal.commit(v2, "3".to_owned()).unwrap();
        assert_eq!(journal.version(), v3);
        assert_eq!(journal.current(), "3");

        assert!(journal.undo().is_some());
        assert_eq!(journal.current(), "2");
        assert!(journal.undo().is_some());
        assert_eq!(journal.current(), "1");
        assert_eq!(journal.undo(), None);

        assert!(journal.redo().is_some());
        assert_eq!(journal.current(), "2");
    }

    #[test]
    fn deep_link_uri_parses_app_route_and_query_values() {
        let uri = BeonuxUri::parse("beonux://calculator/convert?from=inch&to=metre&bare").unwrap();
        assert_eq!(uri.app, "calculator");
        assert_eq!(uri.route, "convert");
        assert_eq!(uri.query_value("from"), Some("inch"));
        assert_eq!(uri.query_value("to"), Some("metre"));
        assert_eq!(uri.query_value("missing"), None);

        assert_eq!(BeonuxUri::parse("https://beonux.com"), None);
        assert_eq!(BeonuxUri::parse("beonux://calculator"), None);
        assert_eq!(BeonuxUri::parse("beonux:///convert"), None);
        assert_eq!(BeonuxUri::parse("beonux://calculator/"), None);

        let diff = DryRunDiff {
            summary: "rename".to_owned(),
            before: "a.txt".to_owned(),
            after: "b.txt".to_owned(),
        };
        assert_eq!(diff.summary, "rename");
    }
}
