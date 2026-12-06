//! Folders of the user's own for what the player writes outside its
//! settings: the background start's log, the update's download, the
//! covers' cache. Under the system's cache folder as before; where the
//! system names none (no home), never the temporary folder's shared
//! `axross-amp` - every user may write there, and another one could have
//! made that name first, or put a link in its place, and have the player
//! write through it or read what they left (axross-files-matrix's fix, its
//! `cache.rs`, ported).

use std::path::{Path, PathBuf};

/// Whether what `meta` describes is the user's own and no one else may
/// write to it.
#[cfg(unix)]
pub fn own(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: geteuid only reads the process's id
    meta.uid() == unsafe { libc::geteuid() } && meta.mode() & 0o022 == 0
}
#[cfg(not(unix))]
pub fn own(_: &std::fs::Metadata) -> bool {
    true
}

/// Whether `link` (a link's own metadata, `symlink_metadata`) is the
/// user's own: only the user (and root) can make or change it.
pub fn own_link(link: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid only reads the process's id
        link.uid() == unsafe { libc::geteuid() }
    }
    #[cfg(not(unix))]
    {
        let _ = link;
        true
    }
}

/// A folder of the user's own under the temporary folder, for where the
/// system names no folder of theirs (no home): `NAME-UID` - never the
/// shared `NAME`, which any user could have made first. It is still made
/// with [`make_private_dir`], which refuses one that is not the user's.
pub fn private_temp(name: &str) -> PathBuf {
    private_temp_in(std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from), name)
}

/// [`private_temp`] with `runtime` the session's own folder
/// (`$XDG_RUNTIME_DIR`): preferred when it is a folder of the user's own,
/// no link and closed to others - no other user can have made a name
/// there first.
pub fn private_temp_in(runtime: Option<PathBuf>, name: &str) -> PathBuf {
    if let Some(r) = runtime.filter(|r| r.is_absolute())
        && std::fs::symlink_metadata(&r).is_ok_and(|m| m.is_dir() && own(&m))
    {
        return r.join(name);
    }
    #[cfg(unix)]
    {
        // SAFETY: geteuid only reads the process's id
        let uid = unsafe { libc::geteuid() };
        std::env::temp_dir().join(format!("{name}-{uid}"))
    }
    #[cfg(not(unix))]
    {
        // (a user's own temporary folder there)
        std::env::temp_dir().join(name)
    }
}

/// The folder, made if need be and kept private (0700): refused when a
/// link of another user's or a file stands in its place, or when it
/// belongs to another user.
pub fn make_private_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        // (the folder itself, opened without following a link - a link in
        // its place, another user's, is refused - and looked at and closed
        // to others through that handle: nothing between the look and the
        // change; a link of the user's own - a dotfile manager's - is
        // followed: only the user can change it)
        let linked_by_us = std::fs::symlink_metadata(dir)
            .is_ok_and(|m| m.file_type().is_symlink() && own_link(&m));
        let flags = if linked_by_us {
            libc::O_DIRECTORY
        } else {
            libc::O_NOFOLLOW | libc::O_DIRECTORY
        };
        let folder = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(flags)
            .open(dir)
            .map_err(|e| {
                if e.raw_os_error() == Some(libc::ELOOP) || e.raw_os_error() == Some(libc::ENOTDIR)
                {
                    std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "a link of another user's, or a file, stands in the folder's place",
                    )
                } else {
                    e
                }
            })?;
        // (one made before, by an older version or a looser umask - but
        // never one of another user's: nothing is written into it)
        let meta = folder.metadata()?;
        {
            use std::os::unix::fs::MetadataExt;
            // SAFETY: geteuid only reads the process's id
            if meta.uid() != unsafe { libc::geteuid() } {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "the folder belongs to another user",
                ));
            }
        }
        let mode = meta.permissions().mode() & 0o777;
        if mode != 0o700 {
            folder.set_permissions(std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(dir)
    }
}

/// [`make_private_dir`] for the folder this one is in, then for this one:
/// a folder kept under a base of the player's (`axross-amp/covers`,
/// `axross-amp/update`) is used only when the base is the user's own and
/// closed to others too - a base another user made first, under the shared
/// temporary folder, is refused although the folder in it would be the
/// user's (they could move it away and put a link in its place).
pub fn make_private_subdir(dir: &Path) -> std::io::Result<()> {
    if let Some(base) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
        make_private_dir(base)?;
    }
    make_private_dir(dir)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::testdir::Scratch;
    use std::os::unix::fs::PermissionsExt;

    fn mode(p: &Path) -> u32 {
        std::fs::symlink_metadata(p).unwrap().permissions().mode() & 0o777
    }

    /// Made 0700; one made before with a looser mode closed to others.
    #[test]
    fn the_folder_is_made_private_and_one_made_before_closed() {
        let s = Scratch::new("private-make");
        let dir = s.join("a/b");
        make_private_dir(&dir).unwrap();
        assert_eq!(mode(&dir), 0o700);
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777)).unwrap();
        make_private_dir(&dir).unwrap();
        assert_eq!(mode(&dir), 0o700);
    }

    /// A file in the folder's place, or a link of another user's, is
    /// refused; a link of the user's own (a dotfile manager's) is followed.
    #[test]
    fn a_file_or_another_user_s_link_in_its_place_is_refused() {
        let s = Scratch::new("private-refuse");
        let file = s.join("file");
        std::fs::write(&file, b"x").unwrap();
        assert!(make_private_dir(&file).is_err());
        let target = s.join("target");
        std::fs::create_dir(&target).unwrap();
        let link = s.join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        // (the user's own link: followed, the folder behind it closed)
        make_private_dir(&link).unwrap();
        assert_eq!(mode(&target), 0o700);
        // (another user's: only where a link can be given away - root)
        if std::os::unix::fs::lchown(&link, Some(65534), Some(65534)).is_ok() {
            assert!(make_private_dir(&link).is_err());
        } else {
            eprintln!("SKIPPED: a link cannot be given to another user here");
        }
        // (a folder of another user's: refused, never written into)
        let theirs = s.join("theirs");
        std::fs::create_dir(&theirs).unwrap();
        if std::os::unix::fs::chown(&theirs, Some(65534), Some(65534)).is_ok() {
            assert!(make_private_dir(&theirs).is_err());
        }
    }

    /// A folder under a base: the base is checked and closed to others
    /// too, and one of another user's is refused (review 0.17.3, L2).
    #[test]
    fn a_folder_under_a_base_needs_the_base_private_too() {
        let s = Scratch::new("private-sub");
        let base = s.join("axross-amp-1");
        std::fs::create_dir(&base).unwrap();
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777)).unwrap();
        make_private_subdir(&base.join("covers")).unwrap();
        assert_eq!(mode(&base), 0o700);
        assert_eq!(mode(&base.join("covers")), 0o700);
        // (a base of another user's: only where a folder can be given away)
        let theirs = s.join("axross-amp-2");
        std::fs::create_dir(&theirs).unwrap();
        std::fs::set_permissions(&theirs, std::fs::Permissions::from_mode(0o777)).unwrap();
        if std::os::unix::fs::chown(&theirs, Some(65534), Some(65534)).is_ok() {
            assert!(make_private_subdir(&theirs.join("covers")).is_err());
            assert!(!theirs.join("covers").exists());
        } else {
            eprintln!("SKIPPED: a folder cannot be given to another user here");
        }
    }

    /// Without a home, the session's own folder is preferred for what
    /// would go under the shared temporary one - when it is the user's own
    /// and no link; else the temporary folder's `NAME-UID`, never `NAME`.
    #[test]
    fn the_session_s_own_folder_is_preferred_to_the_shared_one() {
        let s = Scratch::new("private-runtime");
        let run = s.join("run");
        make_private_dir(&run).unwrap();
        assert_eq!(private_temp_in(Some(run.clone()), "amp"), run.join("amp"));
        let shared = |p: PathBuf| {
            p.starts_with(std::env::temp_dir())
                && p.ends_with(format!(
                    "amp-{}",
                    // SAFETY: geteuid only reads the process's id
                    unsafe { libc::geteuid() }
                ))
        };
        // none, a relative one, a link, one others may write to: not used
        assert!(shared(private_temp_in(None, "amp")));
        assert!(shared(private_temp_in(Some("run".into()), "amp")));
        let link = s.join("link");
        std::os::unix::fs::symlink(&run, &link).unwrap();
        assert!(shared(private_temp_in(Some(link), "amp")));
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(shared(private_temp_in(Some(run), "amp")));
        assert_ne!(
            private_temp_in(None, "axross-amp"),
            std::env::temp_dir().join("axross-amp")
        );
    }
}
