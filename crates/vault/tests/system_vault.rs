//! Writes to the real password store of this computer, under a name of its own.
//!
//! A computer without a screen often has no such store, so this runs only when it
//! is asked for: `cargo test -p forgaya-vault -- --ignored`

use forgaya_actions::KeyVault;
use forgaya_vault::SystemVault;

#[test]
#[ignore = "needs the password store of a system someone is signed in to"]
fn a_key_is_saved_changed_and_forgotten() {
    let vault = SystemVault::new("Forgaya test");
    vault.forget_key().unwrap();
    assert_eq!(vault.key().unwrap(), None);

    vault.save_key("first").unwrap();
    vault.save_key("0123456789abcdef").unwrap();
    // As after a restart of the app.
    let again = SystemVault::new("Forgaya test");
    assert_eq!(again.key().unwrap().as_deref(), Some("0123456789abcdef"));

    vault.forget_key().unwrap();
    assert_eq!(vault.key().unwrap(), None);
    vault.forget_key().unwrap();
}
