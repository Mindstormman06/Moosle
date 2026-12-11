use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use moosle_core::{AccountId, AlertState, Cache, CourseContents, Dashboard, Error, News, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::schema;

const DASHBOARD: &str = "dashboard";
const ALERTS: &str = "alert state";
const NEWS: &str = "news";

/// The cache, kept in one SQLite database for all accounts.
///
/// Each account's data is stored as JSON snapshots keyed by account and kind,
/// so a change to the domain model needs no migration: a snapshot that no
/// longer decodes is logged and treated as a cache miss until the next sync
/// replaces it.
pub struct SqliteCache {
    connection: Mutex<Connection>,
}

impl SqliteCache {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| Error::Storage(format!("Could not create {}: {e}", dir.display())))?;
        }
        Self::from_connection(Connection::open(path).map_err(storage_error)?)
    }

    pub fn in_memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory().map_err(storage_error)?)
    }

    fn from_connection(mut connection: Connection) -> Result<Self> {
        schema::migrate(&mut connection).map_err(storage_error)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // Each statement runs to completion while the lock is held, so a poisoned lock still guards a usable connection.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl SqliteCache {
    fn snapshot<T: DeserializeOwned>(&self, account: &AccountId, kind: &str) -> Result<Option<T>> {
        let json: Option<String> = self
            .connection()
            .query_row(
                "SELECT json FROM snapshot WHERE account = ?1 AND kind = ?2",
                params![account.as_str(), kind],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        let Some(json) = json else {
            return Ok(None);
        };
        match serde_json::from_str(&json) {
            Ok(value) => Ok(Some(value)),
            // Only a cached copy is lost; the next sync stores a fresh one.
            Err(e) => {
                log::warn!("ignoring the cached {kind}, which no longer decodes: {e}");
                Ok(None)
            }
        }
    }

    fn save_snapshot(
        &self,
        account: &AccountId,
        kind: &str,
        value: &impl Serialize,
        at: i64,
    ) -> Result<()> {
        let json = serde_json::to_string(value)
            .map_err(|e| Error::Storage(format!("Could not encode the {kind}: {e}")))?;
        self.connection()
            .execute(
                "INSERT INTO snapshot (account, kind, json, saved_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (account, kind) DO UPDATE SET json = ?3, saved_at = ?4",
                params![account.as_str(), kind, json, at],
            )
            .map_err(storage_error)?;
        Ok(())
    }
}

impl Cache for SqliteCache {
    fn dashboard(&self, account: &AccountId) -> Result<Option<Dashboard>> {
        self.snapshot(account, DASHBOARD)
    }

    fn save_dashboard(&self, account: &AccountId, dashboard: &Dashboard) -> Result<()> {
        self.save_snapshot(account, DASHBOARD, dashboard, dashboard.fetched_at)
    }

    fn alert_state(&self, account: &AccountId) -> Result<Option<AlertState>> {
        self.snapshot(account, ALERTS)
    }

    fn save_alert_state(&self, account: &AccountId, state: &AlertState) -> Result<()> {
        self.save_snapshot(account, ALERTS, state, state.checked)
    }

    fn course_contents(
        &self,
        account: &AccountId,
        course_id: i64,
    ) -> Result<Option<CourseContents>> {
        self.snapshot(account, &contents_kind(course_id))
    }

    fn save_course_contents(&self, account: &AccountId, contents: &CourseContents) -> Result<()> {
        let kind = contents_kind(contents.course_id);
        self.save_snapshot(account, &kind, contents, contents.fetched_at)
    }

    fn news(&self, account: &AccountId) -> Result<Option<News>> {
        self.snapshot(account, NEWS)
    }

    fn save_news(&self, account: &AccountId, news: &News) -> Result<()> {
        self.save_snapshot(account, NEWS, news, news.fetched_at)
    }

    fn forget(&self, account: &AccountId) -> Result<()> {
        self.connection()
            .execute(
                "DELETE FROM snapshot WHERE account = ?1",
                params![account.as_str()],
            )
            .map_err(storage_error)?;
        Ok(())
    }
}

fn contents_kind(course_id: i64) -> String {
    format!("course {course_id}")
}

fn storage_error(error: rusqlite::Error) -> Error {
    Error::Storage(format!("The local cache failed: {error}"))
}

#[cfg(test)]
mod tests;
