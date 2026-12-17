use store::{AccountId, DeviceId, Error, Role, SessionHit, Sha256Hex, Store};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

const DAY: i64 = 24 * 60 * 60;
const TTL: i64 = 30 * DAY;
const NOW: i64 = 1_800_000_000;

#[test]
fn only_the_first_account_can_be_created_and_usernames_ignore_case() -> Result {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    assert!(!store.has_accounts()?);

    let admin = store.create_first_account("Balraj", "$argon2id$hash", Role::Admin)?;
    assert_eq!((admin.id, admin.username.as_str(), admin.role), (AccountId(1), "Balraj", Role::Admin));
    assert!(store.has_accounts()?);
    assert!(matches!(store.create_first_account("other", "$argon2id$x", Role::Admin), Err(Error::AlreadySetUp)));

    let found = store.credentials("BALRAJ")?.map(|c| (c.account.id, c.password_hash));
    assert_eq!(found, Some((AccountId(1), "$argon2id$hash".to_owned())));
    assert!(store.credentials("nobody")?.is_none());
    assert_eq!(store.account(AccountId(1))?.map(|a| a.username), Some("Balraj".to_owned()));
    Ok(())
}

#[test]
fn sessions_slide_and_a_new_password_ends_the_others() -> Result {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    let id = store.create_first_account("a", "h1", Role::Admin)?.id;
    let (one, two) = (Sha256Hex::of(b"one"), Sha256Hex::of(b"two"));
    store.create_session(&one, id, NOW + TTL)?;
    store.create_session(&two, id, NOW + TTL)?;

    assert_eq!(store.touch_session(&one, NOW + 60, TTL)?, Some(SessionHit { account: id, renewed: false }));
    assert_eq!(store.touch_session(&one, NOW + 2 * DAY, TTL)?, Some(SessionHit { account: id, renewed: true }));
    assert_eq!(store.touch_session(&one, NOW + 2 * DAY + 60, TTL)?, Some(SessionHit { account: id, renewed: false }));
    assert_eq!(store.touch_session(&one, NOW + TTL + DAY, TTL)?, Some(SessionHit { account: id, renewed: true }));
    assert_eq!(store.touch_session(&two, NOW + TTL, TTL)?, None);

    let three = Sha256Hex::of(b"three");
    store.create_session(&three, id, NOW + TTL)?;
    store.set_password(id, "h2", Some(&one))?;
    assert_eq!(store.password_hash(id)?, Some("h2".to_owned()));
    assert!(store.touch_session(&one, NOW, TTL)?.is_some());
    assert_eq!(store.touch_session(&three, NOW, TTL)?, None);

    store.delete_session(&one)?;
    assert_eq!(store.touch_session(&one, NOW, TTL)?, None);
    assert!(matches!(store.set_password(AccountId(9), "h", None), Err(Error::UnknownAccount)));
    Ok(())
}

#[test]
fn a_revoked_device_token_no_longer_resolves() -> Result {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    let id = store.create_first_account("a", "h", Role::Admin)?.id;
    let token = Sha256Hex::of(b"rs_token");
    let device = store.create_device(id, "PC de Taurine", &token)?;
    assert_eq!((device.id, device.name.as_str(), device.revoked_at.as_deref()), (DeviceId(1), "PC de Taurine", None));

    let owner = store.use_device(&token)?.map(|o| (o.device, o.account));
    assert_eq!(owner, Some((DeviceId(1), id)));
    assert!(store.devices(id)?[0].last_used_at.is_some());

    assert!(!store.revoke_device(AccountId(2), DeviceId(1))?);
    assert!(store.revoke_device(id, DeviceId(1))?);
    assert!(!store.revoke_device(id, DeviceId(1))?);
    assert_eq!(store.use_device(&token)?, None);
    assert!(store.devices(id)?[0].revoked_at.is_some());
    Ok(())
}

#[test]
fn replacing_a_device_token_keeps_one_entry_and_refuses_the_old_token() -> Result {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    let id = store.create_first_account("a", "h", Role::Admin)?.id;
    let old = Sha256Hex::of(b"rs_old");
    let new = Sha256Hex::of(b"rs_new");
    store.create_device(id, "Sansa", &old)?;
    store.use_device(&old)?;

    let replaced = store.replace_device(id, &old, "Sansa 2", &new)?.map(|d| (d.id, d.name, d.last_used_at));
    assert_eq!(replaced, Some((DeviceId(1), "Sansa 2".to_owned(), None)));
    assert_eq!(store.use_device(&old)?, None);
    assert_eq!(store.use_device(&new)?.map(|o| o.device), Some(DeviceId(1)));
    assert_eq!(store.devices(id)?.len(), 1);

    assert_eq!(store.replace_device(id, &old, "again", &Sha256Hex::of(b"rs_x"))?, None);
    assert_eq!(store.replace_device(AccountId(2), &new, "other", &Sha256Hex::of(b"rs_y"))?, None);
    store.revoke_device(id, DeviceId(1))?;
    assert_eq!(store.replace_device(id, &new, "revoked", &Sha256Hex::of(b"rs_z"))?, None);
    Ok(())
}
