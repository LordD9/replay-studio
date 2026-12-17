use std::fmt;
use std::str::FromStr;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Error, Result, Sha256Hex, Store};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AccountId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Role {
    Admin,
    Member,
}

impl Role {
    fn as_str(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::Member => "member",
        }
    }
}

impl FromStr for Role {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "admin" => Ok(Role::Admin),
            "member" => Ok(Role::Member),
            _ => Err(Error::Corrupt("unknown account role")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Account {
    pub id: AccountId,
    pub username: String,
    pub role: Role,
    /// UTC, `YYYY-MM-DD HH:MM:SS`.
    pub created_at: String,
}

/// An account with the argon2 PHC string of its password.
#[derive(Clone)]
pub struct Credentials {
    pub account: Account,
    pub password_hash: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials").field("account", &self.account).finish_non_exhaustive()
    }
}

/// A device token as listed to its owner. The token itself is never stored, only its SHA-256.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Device {
    pub id: DeviceId,
    pub name: String,
    /// UTC, `YYYY-MM-DD HH:MM:SS`, like the two below.
    pub created_at: String,
    /// Updated at most once a minute.
    pub last_used_at: Option<String>,
    pub revoked_at: Option<String>,
}

/// The owner of a live device token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceOwner {
    pub device: DeviceId,
    pub account: AccountId,
}

/// A live browser session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionHit {
    pub account: AccountId,
    /// Its expiry moved to `now + ttl`, so the cookie should be sent again.
    pub renewed: bool,
}

/// Unix seconds.
pub type UnixTime = i64;

/// A session is pushed back to `now + ttl` once it is this much closer to its end, not on every request.
const RENEW_AFTER_S: i64 = 24 * 60 * 60;

const ACCOUNT_COLUMNS: &str = "id, username, role, created_at";

fn account(r: &rusqlite::Row<'_>) -> rusqlite::Result<(i64, String, String, String)> {
    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
}

fn into_account((id, username, role, created_at): (i64, String, String, String)) -> Result<Account> {
    Ok(Account { id: AccountId(id), username, role: role.parse()?, created_at })
}

impl Store {
    pub fn has_accounts(&self) -> Result<bool> {
        Ok(self.db.query_row("SELECT EXISTS (SELECT 1 FROM accounts)", [], |r| r.get(0))?)
    }

    /// Creates the first account. Fails with [`Error::AlreadySetUp`] once any account exists, in the same
    /// transaction, so two concurrent setups cannot both win.
    pub fn create_first_account(&mut self, username: &str, password_hash: &str, role: Role) -> Result<Account> {
        let tx = self.db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let exists: bool = tx.query_row("SELECT EXISTS (SELECT 1 FROM accounts)", [], |r| r.get(0))?;
        if exists {
            return Err(Error::AlreadySetUp);
        }
        tx.execute(
            "INSERT INTO accounts (username, password_hash, role) VALUES (?1, ?2, ?3)",
            params![username, password_hash, role.as_str()],
        )?;
        let id = tx.last_insert_rowid();
        let row = tx.query_row(&format!("SELECT {ACCOUNT_COLUMNS} FROM accounts WHERE id = ?1"), [id], account)?;
        tx.commit()?;
        into_account(row)
    }

    /// Usernames compare case-insensitively (ASCII).
    pub fn credentials(&self, username: &str) -> Result<Option<Credentials>> {
        let row = self
            .db
            .query_row(
                &format!("SELECT {ACCOUNT_COLUMNS}, password_hash FROM accounts WHERE username = ?1"),
                [username],
                |r| Ok((account(r)?, r.get::<_, String>(4)?)),
            )
            .optional()?;
        row.map(|(row, password_hash)| Ok(Credentials { account: into_account(row)?, password_hash })).transpose()
    }

    pub fn account(&self, id: AccountId) -> Result<Option<Account>> {
        let row = self
            .db
            .query_row(&format!("SELECT {ACCOUNT_COLUMNS} FROM accounts WHERE id = ?1"), [id.0], account)
            .optional()?;
        row.map(into_account).transpose()
    }

    pub fn password_hash(&self, id: AccountId) -> Result<Option<String>> {
        Ok(self.db.query_row("SELECT password_hash FROM accounts WHERE id = ?1", [id.0], |r| r.get(0)).optional()?)
    }

    /// Replaces the password and ends every session of the account but `keep`.
    pub fn set_password(&mut self, id: AccountId, password_hash: &str, keep: Option<&Sha256Hex>) -> Result<()> {
        let tx = self.db.transaction()?;
        let changed =
            tx.execute("UPDATE accounts SET password_hash = ?1 WHERE id = ?2", params![password_hash, id.0])?;
        if changed == 0 {
            return Err(Error::UnknownAccount);
        }
        tx.execute(
            "DELETE FROM sessions WHERE account_id = ?1 AND id_sha256 IS NOT ?2",
            params![id.0, keep.map(Sha256Hex::as_str)],
        )?;
        Ok(tx.commit()?)
    }

    /// Stores a session under the SHA-256 of its id. Drops the expired ones on the way.
    pub fn create_session(&mut self, id: &Sha256Hex, account: AccountId, expires_at: UnixTime) -> Result<()> {
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM sessions WHERE expires_at <= unixepoch()", [])?;
        tx.execute(
            "INSERT INTO sessions (id_sha256, account_id, expires_at) VALUES (?1, ?2, ?3)",
            params![id.as_str(), account.0, expires_at],
        )?;
        Ok(tx.commit()?)
    }

    /// The live session under `id`, pushed back to `now + ttl_s` when it is a day or more closer to its end.
    pub fn touch_session(&mut self, id: &Sha256Hex, now: UnixTime, ttl_s: i64) -> Result<Option<SessionHit>> {
        let row: Option<(i64, i64)> = self
            .db
            .query_row(
                "SELECT account_id, expires_at FROM sessions WHERE id_sha256 = ?1 AND expires_at > ?2",
                params![id.as_str(), now],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((account, expires_at)) = row else { return Ok(None) };
        let renewed = expires_at <= now + ttl_s - RENEW_AFTER_S;
        if renewed {
            self.db.execute(
                "UPDATE sessions SET expires_at = ?1 WHERE id_sha256 = ?2",
                params![now + ttl_s, id.as_str()],
            )?;
        }
        Ok(Some(SessionHit { account: AccountId(account), renewed }))
    }

    pub fn delete_session(&mut self, id: &Sha256Hex) -> Result<()> {
        self.db.execute("DELETE FROM sessions WHERE id_sha256 = ?1", [id.as_str()])?;
        Ok(())
    }

    pub fn create_device(&mut self, account: AccountId, name: &str, token: &Sha256Hex) -> Result<Device> {
        self.db.execute(
            "INSERT INTO device_tokens (account_id, name, token_sha256) VALUES (?1, ?2, ?3)",
            params![account.0, name, token.as_str()],
        )?;
        let id = DeviceId(self.db.last_insert_rowid());
        self.devices(account)?.into_iter().find(|d| d.id == id).ok_or(Error::Corrupt("device vanished"))
    }

    /// Gives the live device of `account` whose token is `old` the token `new` and the name `name`, in place,
    /// so a PC that pairs again keeps one entry. `None` when `old` is no live token of `account`.
    pub fn replace_device(
        &mut self,
        account: AccountId,
        old: &Sha256Hex,
        name: &str,
        new: &Sha256Hex,
    ) -> Result<Option<Device>> {
        let id = self
            .db
            .query_row(
                "UPDATE device_tokens
                 SET token_sha256 = ?1, name = ?2, created_at = CURRENT_TIMESTAMP, last_used_at = NULL
                 WHERE token_sha256 = ?3 AND account_id = ?4 AND revoked_at IS NULL
                 RETURNING id",
                params![new.as_str(), name, old.as_str(), account.0],
                |r| r.get(0).map(DeviceId),
            )
            .optional()?;
        let Some(id) = id else { return Ok(None) };
        Ok(self.devices(account)?.into_iter().find(|d| d.id == id))
    }

    /// Oldest first, revoked ones included.
    pub fn devices(&self, account: AccountId) -> Result<Vec<Device>> {
        let mut stmt = self.db.prepare(
            "SELECT id, name, created_at, last_used_at, revoked_at FROM device_tokens WHERE account_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map([account.0], |r| {
            Ok(Device {
                id: DeviceId(r.get(0)?),
                name: r.get(1)?,
                created_at: r.get(2)?,
                last_used_at: r.get(3)?,
                revoked_at: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// `false` when `account` has no live device `id`.
    pub fn revoke_device(&mut self, account: AccountId, id: DeviceId) -> Result<bool> {
        let changed = self.db.execute(
            "UPDATE device_tokens SET revoked_at = CURRENT_TIMESTAMP
             WHERE id = ?1 AND account_id = ?2 AND revoked_at IS NULL",
            params![id.0, account.0],
        )?;
        Ok(changed == 1)
    }

    /// The owner of the live token whose SHA-256 is `token`. Records the use, at most once a minute.
    pub fn use_device(&mut self, token: &Sha256Hex) -> Result<Option<DeviceOwner>> {
        let owner = self
            .db
            .query_row(
                "SELECT id, account_id FROM device_tokens WHERE token_sha256 = ?1 AND revoked_at IS NULL",
                [token.as_str()],
                |r| Ok(DeviceOwner { device: DeviceId(r.get(0)?), account: AccountId(r.get(1)?) }),
            )
            .optional()?;
        if let Some(owner) = owner {
            self.db.execute(
                "UPDATE device_tokens SET last_used_at = CURRENT_TIMESTAMP
                 WHERE id = ?1 AND (last_used_at IS NULL OR last_used_at < datetime('now', '-1 minute'))",
                [owner.device.0],
            )?;
        }
        Ok(owner)
    }
}
