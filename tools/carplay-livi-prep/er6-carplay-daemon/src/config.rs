use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub width: u16,
    pub height: u16,
    pub fps: u16,
    pub top: u16,
    pub bottom: u16,
    pub interval_ms: u64,
    pub timeout_ms: u64,
    pub dry_run: bool,
    pub lock_path: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            width: 960, height: 1280, fps: 30, top: 80, bottom: 80,
            interval_ms: 1000, timeout_ms: 6000, dry_run: true,
            lock_path: "/tmp/er6-projection.lock".into(),
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), &'static str> {
        if (self.width, self.height, self.fps) != (960, 1280, 30) {
            return Err("unsupported portrait mode");
        }
        if self.top.saturating_add(self.bottom) >= self.height {
            return Err("empty viewport");
        }
        if !(100..=5000).contains(&self.interval_ms)
            || !(2 * self.interval_ms..=60000).contains(&self.timeout_ms)
        {
            return Err("invalid heartbeat timing");
        }
        if !self.dry_run {
            return Err("hardware backend unavailable");
        }
        if self.lock_path.extension().is_none_or(|ext| ext != "lock")
            || self.lock_path.starts_with("/data/hellocar")
            || self.lock_path.components().any(|c| c == std::path::Component::ParentDir)
            || self.lock_path.to_string_lossy().contains('\0')
        {
            return Err("invalid lock path");
        }
        Ok(())
    }
}
