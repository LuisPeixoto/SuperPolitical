//! One program for each game. SQLite could do it by itself, but then nobody could read while a save waits for the disk.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

use crate::{Result, SaveError};

/// Held while a game is open. The system lets it go by itself when the program ends, however it ends.
pub(crate) struct Lock {
    file: Option<File>,
    path: PathBuf,
}

impl Lock {
    pub fn take(game: &Path) -> Result<Self> {
        let mut name = game.as_os_str().to_owned();
        name.push("-lock");
        let path = PathBuf::from(name);
        for _ in 0..10 {
            let file = File::options().create(true).truncate(false).write(true).open(&path).map_err(SaveError::File)?;
            match file.try_lock() {
                // Whoever had it may have removed the file between the two lines above. Then this is the lock of nothing.
                Ok(()) if path.exists() => return Ok(Self { file: Some(file), path }),
                Ok(()) => {}
                Err(TryLockError::WouldBlock) => return Err(SaveError::InUse),
                Err(TryLockError::Error(why)) => return Err(SaveError::File(why)),
            }
        }
        Err(SaveError::InUse)
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Removed while it is still ours. If that fails, what stays is an empty file that locks nothing.
        let _ = std::fs::remove_file(&self.path);
        self.file = None;
    }
}
