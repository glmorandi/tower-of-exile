//! Where the profile lives: a file on desktop, localStorage in the browser.

#[cfg(not(target_arch = "wasm32"))]
fn path() -> std::path::PathBuf {
    std::env::var_os("TOE_SAVE").map(Into::into).unwrap_or_else(|| {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default();
        std::path::Path::new(&home).join(".tower_of_exile.json")
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn read() -> Option<String> {
    match std::fs::read_to_string(path()) {
        Ok(text) => Some(text),
        Err(e) => {
            // A save that exists but can't be read must not be written over.
            if e.kind() != std::io::ErrorKind::NotFound {
                set_aside();
            }
            None
        }
    }
}

/// Writes beside the save and renames, so a crash never leaves half a file.
#[cfg(not(target_arch = "wasm32"))]
pub fn write(text: &str) -> bool {
    let temp = path().with_extension("tmp");
    std::fs::write(&temp, text).and_then(|_| std::fs::rename(&temp, path())).is_ok()
}

/// Keeps an unreadable save instead of overwriting it.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_aside() {
    let _ = std::fs::rename(path(), path().with_extension("broken"));
}

#[cfg(target_arch = "wasm32")]
const KEY: &str = "tower_of_exile";

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
pub fn read() -> Option<String> {
    storage()?.get_item(KEY).ok()?
}

#[cfg(target_arch = "wasm32")]
pub fn write(text: &str) -> bool {
    storage().is_some_and(|s| s.set_item(KEY, text).is_ok())
}

#[cfg(target_arch = "wasm32")]
pub fn set_aside() {
    if let (Some(s), Some(old)) = (storage(), read()) {
        let _ = s.set_item("tower_of_exile.broken", &old);
    }
}
