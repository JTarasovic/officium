//! Keeps the API.bible key, read from standard input, in the OS's keychain,
//! or in the settings file where there's none:
//! `<key> | cargo run -p officium-core --example api-key`.
//! `--delete` forgets it, and the passages read with it.

use std::io::Read;

use officium_core::bible::api::Cache;
use officium_core::settings::{Kept, Settings};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::user().ok_or("no config folder")?;
    if std::env::args().nth(1).as_deref() == Some("--delete") {
        settings.delete_api_key()?;
        if let Some(cache) = Cache::user() {
            cache.clear()?;
        }
        println!("The key and the passages read with it are gone.");
        return Ok(());
    }
    let mut key = String::new();
    std::io::stdin().read_to_string(&mut key)?;
    if key.trim().is_empty() {
        return Err("no key on standard input".into());
    }
    match settings.set_api_key(&key)? {
        Kept::Keychain => println!("The key is in the keychain."),
        Kept::File => println!("There's no keychain: the key is in the settings file."),
    }
    Ok(())
}
