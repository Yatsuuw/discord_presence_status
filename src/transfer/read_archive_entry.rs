//! Size-limited reading of one archive file.

use std::io::Read;

use crate::error::AppError;

/// Reads the whole content of an archive file, refusing more than `limit`
/// bytes.
///
/// The size written in the archive is not trusted: reading stops one byte
/// past the limit, so a forged archive cannot exhaust the memory.
///
/// # Errors
///
/// Returns [`AppError::ArchiveTooLarge`] above the limit and
/// [`AppError::InvalidArchive`] when the data cannot be decompressed.
pub fn read_archive_entry(entry: impl Read, limit: u64) -> Result<Vec<u8>, AppError> {
    let mut content = Vec::new();
    entry
        .take(limit.saturating_add(1))
        .read_to_end(&mut content)
        .map_err(|error| AppError::InvalidArchive(error.to_string()))?;

    if u64::try_from(content.len()).unwrap_or(u64::MAX) > limit {
        Err(AppError::ArchiveTooLarge {
            max_megabytes: limit / (1024 * 1024),
        })
    } else {
        Ok(content)
    }
}
