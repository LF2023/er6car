use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Lease {
    path: PathBuf,
    file: File,
    owner: String,
    released: bool,
}

#[cfg(unix)]
fn same_file(path: &Path, file: &File) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let a = fs::symlink_metadata(path)?;
    let b = file.metadata()?;
    Ok(a.is_file() && a.dev() == b.dev() && a.ino() == b.ino())
}

#[cfg(not(unix))]
fn same_file(path: &Path, _: &File) -> io::Result<bool> {
    Ok(fs::symlink_metadata(path)?.is_file())
}

fn stale(record: &str) -> bool {
    let mut fields = record.split_whitespace();
    let first = fields.next();
    let value = match first {
        Some("HiCar" | "CarPlay") => fields.next(),
        other => other,
    };
    let Some(pid) = value.and_then(|s| s.parse::<u32>().ok()) else { return false };
    if fields.next().is_some() || !(1..=4194304).contains(&pid) {
        return false;
    }
    cfg!(target_os = "linux")
        && Path::new("/proc/self").is_dir()
        && matches!(fs::metadata(format!("/proc/{pid}")), Err(e) if e.kind() == io::ErrorKind::NotFound)
}

fn record(file: &File) -> io::Result<String> {
    use std::io::Seek;
    let mut reader = file;
    reader.rewind()?;
    let mut data = Vec::new();
    reader.take(129).read_to_end(&mut data)?;
    if data.len() > 128 { return Ok(String::new()); }
    Ok(String::from_utf8(data).unwrap_or_default())
}

impl Lease {
    // None means occupied or unverifiable. All participants must use the same path.
    pub fn acquire(path: &Path) -> io::Result<Option<Self>> {
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let dir = fs::canonicalize(parent)?;
        if dir.starts_with("/data/hellocar") || path.extension().is_none_or(|e| e != "lock") {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "unsafe lock path"));
        }
        let path = dir.join(path.file_name().ok_or(io::ErrorKind::InvalidInput)?);
        for _ in 0..3 {
            match OpenOptions::new().read(true).write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let owner = format!("CarPlay {}\n", std::process::id());
                    if let Err(err) = file.lock().and_then(|()| file.write_all(owner.as_bytes())) {
                        if same_file(&path, &file).unwrap_or(false) {
                            fs::remove_file(&path)?;
                        }
                        return Err(err);
                    }
                    let lease = Self { path, file, owner, released: false };
                    return Ok(lease.owns()?.then_some(lease));
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    if !fs::symlink_metadata(&path)?.is_file() { return Ok(None); }
                    let file = File::open(&path)?;
                    if file.try_lock().is_err() || !same_file(&path, &file)?
                        || !stale(&record(&file)?)
                    {
                        return Ok(None);
                    }
                    fs::remove_file(&path)?;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(None)
    }

    pub fn owns(&self) -> io::Result<bool> {
        if self.released { return Ok(false); }
        match same_file(&self.path, &self.file) {
            Ok(true) => Ok(record(&self.file)? == self.owner),
            Ok(false) => Ok(false),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    pub fn release(&mut self) -> io::Result<()> {
        if self.owns()? { fs::remove_file(&self.path)?; }
        self.released = true;
        Ok(())
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let _ = self.release();
    }
}
