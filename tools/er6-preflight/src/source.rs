use crate::sha256;
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Component, Path, PathBuf};

#[derive(PartialEq, Debug, Clone, Copy)]
pub(crate) enum Kind { File, Directory, Link, Other }

pub(crate) trait Source {
    fn kind(&self, name: &str) -> io::Result<Kind>;
    fn read(&self, name: &str) -> io::Result<String>;
    fn hash(&self, name: &str) -> io::Result<String>;
    fn list(&self, name: &str) -> io::Result<Vec<String>>;
}

pub(crate) fn relative(name: &str) -> bool {
    !name.contains(['\\', ':', '\0']) && !name.starts_with('/')
        && name.split('/').any(|p| !p.is_empty() && p != ".")
        && Path::new(name).components().all(|p| matches!(p, Component::Normal(_) | Component::CurDir))
}

fn classify(m: &fs::Metadata) -> Kind {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 { return Kind::Link; }
    }
    if m.is_symlink() { Kind::Link }
    else if m.is_dir() { Kind::Directory }
    else if m.is_file() { Kind::File }
    else { Kind::Other }
}

// Pin each component before inspecting it. Only reopen verified regular files
// via our own descriptor, never via the original, replaceable directory entry.
#[cfg(target_os = "linux")]
enum Node { Pinned(File), Link }
#[cfg(not(target_os = "linux"))]
struct Node(PathBuf);

impl Node {
    #[cfg(target_os = "linux")]
    fn open(path: &Path) -> io::Result<Self> {
        use std::os::unix::fs::OpenOptionsExt;
        const O_PATH: i32 = 0o10000000;
        const NOFOLLOW: i32 = if cfg!(any(target_arch = "arm", target_arch = "aarch64")) {
            0o100000
        } else {
            0o400000
        };
        // DrvFS may report the target type for an O_PATH handle to a link.
        if fs::symlink_metadata(path)?.is_symlink() { return Ok(Self::Link); }
        File::options().read(true).custom_flags(O_PATH | NOFOLLOW).open(path).map(Self::Pinned)
    }

    #[cfg(not(target_os = "linux"))]
    fn open(path: &Path) -> io::Result<Self> {
        fs::symlink_metadata(path)?;
        Ok(Self(path.to_owned()))
    }

    #[cfg(target_os = "linux")]
    fn path(&self) -> PathBuf {
        use std::os::unix::io::AsRawFd;
        let Self::Pinned(file) = self else { unreachable!("link has no handle") };
        PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()))
    }

    #[cfg(not(target_os = "linux"))]
    fn path(&self) -> PathBuf { self.0.clone() }

    fn kind(&self) -> io::Result<Kind> {
        #[cfg(target_os = "linux")]
        let m = match self {
            Self::Link => return Ok(Kind::Link),
            Self::Pinned(file) => file.metadata()?,
        };
        #[cfg(not(target_os = "linux"))]
        let m = fs::symlink_metadata(&self.0)?;
        Ok(classify(&m))
    }

    fn child(&self, part: &std::ffi::OsStr) -> io::Result<Self> {
        if self.kind()? != Kind::Directory { return Err(io::ErrorKind::PermissionDenied.into()); }
        Self::open(&self.path().join(part))
    }
}

pub struct Root(Node);

impl Root {
    pub fn new(path: &Path) -> io::Result<Self> {
        if path.as_os_str().is_empty() { return Err(io::ErrorKind::InvalidInput.into()); }
        let full = std::env::current_dir()?.join(path);
        let mut base = PathBuf::new();
        let mut node = None;
        for part in full.components() {
            match part {
                Component::Prefix(_) => base.push(part),
                Component::RootDir => {
                    base.push(part);
                    node = Some(Node::open(&base)?);
                }
                Component::Normal(p) => {
                    node = Some(node.as_ref().ok_or(io::ErrorKind::InvalidInput)?.child(p)?);
                }
                Component::CurDir => (),
                Component::ParentDir => return Err(io::ErrorKind::InvalidInput.into()),
            }
        }
        let root = node.ok_or(io::ErrorKind::InvalidInput)?;
        if root.kind()? != Kind::Directory { return Err(io::ErrorKind::InvalidInput.into()); }
        Ok(Self(root))
    }

    fn resolve(&self, name: &str) -> io::Result<Node> {
        if !relative(name) { return Err(io::ErrorKind::PermissionDenied.into()); }
        let mut node = None;
        for part in Path::new(name).components() {
            if let Component::Normal(p) = part {
                node = Some(node.as_ref().unwrap_or(&self.0).child(p)?);
            }
        }
        node.ok_or(io::ErrorKind::InvalidInput.into())
    }

    fn file(&self, name: &str) -> io::Result<File> {
        let node = self.resolve(name)?;
        if node.kind()? != Kind::File { return Err(io::ErrorKind::PermissionDenied.into()); }
        File::open(node.path())
    }
}

impl Source for Root {
    fn kind(&self, name: &str) -> io::Result<Kind> { self.resolve(name)?.kind() }

    fn read(&self, name: &str) -> io::Result<String> {
        const LIMIT: u64 = 4 * 1024 * 1024;
        let mut text = String::new();
        self.file(name)?.take(LIMIT + 1).read_to_string(&mut text)?;
        if text.len() as u64 > LIMIT { return Err(io::ErrorKind::InvalidData.into()); }
        Ok(text)
    }

    fn hash(&self, name: &str) -> io::Result<String> {
        sha256::digest(BufReader::new(self.file(name)?))
    }

    fn list(&self, name: &str) -> io::Result<Vec<String>> {
        let dir = self.resolve(name)?;
        if dir.kind()? != Kind::Directory { return Err(io::ErrorKind::PermissionDenied.into()); }
        fs::read_dir(dir.path())?.map(|entry| {
            entry?.file_name().into_string().map_err(|_| io::ErrorKind::InvalidData.into())
        }).collect()
    }
}
