#![allow(dead_code)]
use std::{
    fs::{self, File, OpenOptions},
    io::{Seek, Write},
    os::windows::fs::OpenOptionsExt,
    path::Path,
};
fn prefix(path: &Path) -> String {
    let key = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_owned())
        .to_string_lossy()
        .to_lowercase();
    format!("arc-mcp-{}-", &crate::model::hash(key.as_bytes())[..24])
}
pub struct Meter {
    file: Option<File>,
    values: [u64; 5],
}
impl Meter {
    pub fn new(path: &Path) -> Self {
        let target =
            std::env::temp_dir().join(format!("{}{}.stats", prefix(path), std::process::id()));
        // FILE_FLAG_DELETE_ON_CLOSE: never persist query logs or modify the map.
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .custom_flags(0x04000000)
            .open(target)
            .ok();
        Self {
            file,
            values: [0; 5],
        }
    }
    pub fn record(&mut self, bytes: usize, saved: usize, error: bool) {
        for (value, inc) in self.values.iter_mut().zip([
            1,
            (saved > 0) as u64,
            bytes as u64,
            saved as u64,
            error as u64,
        ]) {
            *value = value.saturating_add(inc)
        }
        if let Some(f) = self.file.as_mut() {
            let data: Vec<_> = self.values.iter().flat_map(|x| x.to_le_bytes()).collect();
            let _ = f.rewind().and_then(|_| f.write_all(&data));
        }
    }
}
pub fn totals(path: &Path) -> [u64; 5] {
    use std::io::Read;
    let mut sum = [0u64; 5];
    let key = prefix(path);
    if let Ok(files) = fs::read_dir(std::env::temp_dir()) {
        for e in files.flatten() {
            let n = e.file_name();
            let n = n.to_string_lossy();
            if !n.starts_with(&key) || !n.ends_with(".stats") {
                continue;
            }
            let mut buf = [0; 40];
            if File::open(e.path())
                .and_then(|mut f| f.read_exact(&mut buf))
                .is_ok()
            {
                for (s, b) in sum.iter_mut().zip(buf.chunks_exact(8)) {
                    *s = s.saturating_add(u64::from_le_bytes(b.try_into().unwrap()))
                }
            }
        }
    }
    sum
}
#[test]
fn live_counts() {
    let path = std::env::temp_dir().join(format!("stats-test-{}", std::process::id()));
    let mut meter = Meter::new(&path);
    meter.record(20, 80, false);
    meter.record(42, 0, true);
    assert_eq!(totals(&path), [2, 1, 62, 80, 1]);
    drop(meter);
    assert_eq!(totals(&path), [0; 5]);
}
