//! Restrict test revisions to single-link regular files in a disposable fixture.
use super::Fixture;
use rustix::fs::{Mode, OFlags, RenameFlags, ResolveFlags, openat2, renameat_with};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Write},
    os::unix::fs::MetadataExt,
    path::Path,
};

const REFUSED: &str = "fixture identity or content changed";
const ROOT: &str = ".";
// Name the only supported reason for rewriting disposable input.
pub enum ReplaceIntent {
    ReviseFixture,
}
// Bind the permission to one open file and its owning repository.
pub struct Permit<'a> {
    owner: &'a Fixture,
    path: &'a str,
    file: File,
}
// Retain the original inode until validation finishes.
const SHA_BYTES: usize = 32;
const SINGLE_LINK: u64 = 1;
// Pin the observed file as well as its digest.
pub struct Version {
    device: u64,
    inode: u64,
    digest: [u8; SHA_BYTES],
    original: File,
}

fn checked(file: &File) -> io::Result<std::fs::Metadata> {
    let meta = file.metadata()?;
    // Existing entries must have no second name outside the fixture.
    if !meta.is_file() || meta.nlink() != SINGLE_LINK {
        // Reject the operation before writing any bytes.
        return Err(io::Error::other(REFUSED));
    }
    Ok(meta)
}

fn digest(mut file: &File) -> io::Result<[u8; SHA_BYTES]> {
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    Ok(hash.finalize().into())
    // boring:reason[51] Both streams must survive the copy and finalization.
}

impl Fixture {
    // boring:reason[50] Pass rustix bit flags directly to openat2 by value.
    fn confined(&self, path: &str, flags: OFlags, mode: Mode) -> io::Result<File> {
        let root = File::open(self.path())?;
        Ok(openat2(
            &root,
            path,
            flags | OFlags::CLOEXEC | OFlags::NONBLOCK,
            mode,
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
        )?
        .into())
    }
    pub fn create_new(&self, path: &str, bytes: &[u8]) -> io::Result<()> {
        self.confined(
            path,
            OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY,
            Mode::RUSR | Mode::WUSR,
        )?
        .write_all(bytes)
    }
    pub fn version(&self, path: &str) -> io::Result<Version> {
        let original = self.confined(path, OFlags::RDONLY, Mode::empty())?;
        let meta = checked(&original)?;
        Ok(Version {
            device: meta.dev(),
            inode: meta.ino(),
            digest: digest(&original)?,
            original,
        })
    }
    pub fn permit<'a>(&'a self, path: &'a str) -> io::Result<Permit<'a>> {
        let file = self.confined(path, OFlags::RDWR, Mode::empty())?;
        checked(&file)?;
        Ok(Permit {
            owner: self,
            path,
            file,
        })
    }
    fn parent(&self, path: &str) -> io::Result<File> {
        let parent = Path::new(path)
            .parent()
            .and_then(Path::to_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(ROOT);
        self.confined(parent, OFlags::DIRECTORY | OFlags::RDONLY, Mode::empty())
    }
    pub fn move_new(&self, src: &str, dst: &str) -> io::Result<()> {
        let leaf = |p: &str| {
            // Only a final component can be resolved relative to the held parent.
            Path::new(p)
                .file_name()
                .map(ToOwned::to_owned)
                .ok_or_else(|| io::Error::other(REFUSED))
        };
        renameat_with(
            self.parent(src)?,
            leaf(src)?,
            self.parent(dst)?,
            leaf(dst)?,
            RenameFlags::NOREPLACE,
        )?;
        Ok(())
    }
}

// boring:reason[50] Consume both proofs once so another revision needs fresh evidence.
pub fn replace_checked(
    // boring:reason[50] Require an explicit intent at the call site.
    ReplaceIntent::ReviseFixture: ReplaceIntent,
    // boring:reason[50] The non-cloneable permission is spent by this call.
    permit: Permit<'_>,
    // boring:reason[50] A snapshot is consumed together with the permission.
    expected: Version,
    content: &[u8],
) -> io::Result<()> {
    let mut file = permit.file;
    file.try_lock().map_err(io::Error::other)?;
    let held = checked(&file)?;
    let current = permit.owner.version(permit.path)?;
    // Pin the original inode through verification and write only through the locked descriptor.
    if checked(&expected.original)?.ino() != held.ino()
        || held.dev() != expected.device
        || held.ino() != expected.inode
        || current.device != expected.device
        || current.inode != expected.inode
        || current.digest != expected.digest
    {
        // Reject the operation before writing any bytes.
        return Err(io::Error::other(REFUSED));
    }
    file.write_all(content)?;
    rustix::fs::ftruncate(&file, content.len() as u64)?;
    file.sync_all()?;
    file.unlock()
    // boring:reason[51] Hold the exclusive lock through the final synchronization.
}
