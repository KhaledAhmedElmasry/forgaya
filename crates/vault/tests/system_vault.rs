//! Writes to the real password store of this computer, under a name of its own.
#![cfg(windows)]

use forgaya_actions::KeyVault;
use forgaya_vault::SystemVault;

#[test]
fn a_key_is_saved_changed_and_forgotten() {
    let vault = SystemVault::new("Forgaya test");
    vault.forget_key().unwrap();
    assert_eq!(vault.key().unwrap(), None);

    vault.save_key("first").unwrap();
    vault.save_key("0123456789abcdef").unwrap();
    assert_eq!(vault.key().unwrap().as_deref(), Some("0123456789abcdef"));
    // As after a restart of the app.
    let again = SystemVault::new("Forgaya test");
    assert_eq!(again.key().unwrap().as_deref(), Some("0123456789abcdef"));

    vault.forget_key().unwrap();
    assert_eq!(vault.key().unwrap(), None);
    vault.forget_key().unwrap();
}
