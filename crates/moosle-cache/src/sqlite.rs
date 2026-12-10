use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use moosle_core::{AccountId, Cache, Dashboard, Error, Result};
use rusqlite::{params, Connection, OptionalExtension};

use crate::schema;

const DASHBOARD: &str = "dashboard";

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

impl Cache for SqliteCache {
    fn dashboard(&self, account: &AccountId) -> Result<Option<Dashboard>> {
        let json: Option<String> = self
            .connection()
            .query_row(
                "SELECT json FROM snapshot WHERE account = ?1 AND kind = ?2",
                params![account.as_str(), DASHBOARD],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        let Some(json) = json else {
            return Ok(None);
        };
        match serde_json::from_str(&json) {
            Ok(dashboard) => Ok(Some(dashboard)),
            // Only a cached copy is lost; the next sync stores a fresh one.
            Err(e) => {
                log::warn!("ignoring the cached dashboard, which no longer decodes: {e}");
                Ok(None)
            }
        }
    }

    fn save_dashboard(&self, account: &AccountId, dashboard: &Dashboard) -> Result<()> {
        let json = serde_json::to_string(dashboard)
            .map_err(|e| Error::Storage(format!("Could not encode the dashboard: {e}")))?;
        self.connection()
            .execute(
                "INSERT INTO snapshot (account, kind, json, saved_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (account, kind) DO UPDATE SET json = ?3, saved_at = ?4",
                params![account.as_str(), DASHBOARD, json, dashboard.fetched_at],
            )
            .map_err(storage_error)?;
        Ok(())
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

fn storage_error(error: rusqlite::Error) -> Error {
    Error::Storage(format!("The local cache failed: {error}"))
}

#[cfg(test)]
mod tests;
