//! Writes to the real password store of this computer, under a name of its own.
#![cfg(windows)]

use forgaya_actions::KeyVault;
use forgaya_vault::SystemVault;

#[test]
fn a_key_is_saved_changed_and_forgotten() {
    let vault = SystemVault::new("Forgaya test", "TMDB key");
    vault.forget_key().unwrap();
    assert_eq!(vault.key().unwrap(), None);

    vault.save_key("first").unwrap();
    vault.save_key("0123456789abcdef").unwrap();
    assert_eq!(vault.key().unwrap().as_deref(), Some("0123456789abcdef"));
    // As after a restart of the app.
    let again = SystemVault::new("Forgaya test", "TMDB key");
    assert_eq!(again.key().unwrap().as_deref(), Some("0123456789abcdef"));

    vault.forget_key().unwrap();
    assert_eq!(vault.key().unwrap(), None);
    vault.forget_key().unwrap();
}

#[test]
fn two_passwords_of_one_app_do_not_mix() {
    let one = SystemVault::new("Forgaya test", "first of two");
    let two = SystemVault::new("Forgaya test", "second of two");
    one.save_key("one").unwrap();
    two.save_key("two").unwrap();

    one.forget_key().unwrap();

    let again = SystemVault::new("Forgaya test", "second of two");
    assert_eq!(again.key().unwrap().as_deref(), Some("two"));
    two.forget_key().unwrap();
}
