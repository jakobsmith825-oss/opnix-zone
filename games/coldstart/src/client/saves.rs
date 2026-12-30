//! Lives and their worlds, as files. Written beside the old one and only then put in its place, so that
//! a machine that stops in the middle of it takes nothing with it.

use crate::sim::{body::Life, game::WorldSave};
use std::path::{Path, PathBuf};

/// How many lives there is room for.
pub const LIVES: usize = 5;
/// Raised whenever what is written changes.
const VERSION: u32 = 1;
const MARK: &[u8; 4] = b"COLD";

/// Somebody, and the world they keep.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Kept {
    pub life: Life,
    pub world: WorldSave,
}

fn path(dir: &Path, n: usize) -> PathBuf {
    dir.join(format!("life-{}.cold", n + 1))
}

pub fn read(dir: &Path, n: usize) -> Option<Kept> {
    [path(dir, n), path(dir, n).with_extension("before")].iter().find_map(|p| {
        let all = std::fs::read(p).ok()?;
        let body = all.strip_prefix(MARK)?.strip_prefix(&VERSION.to_le_bytes())?;
        let k: Kept = bincode::deserialize(body).ok()?;
        k.life.is_whole().then_some(k)
    })
}

pub fn write(dir: &Path, n: usize, k: &Kept) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut all = MARK.to_vec();
    all.extend(VERSION.to_le_bytes());
    all.extend(bincode::serialize(k).map_err(std::io::Error::other)?);
    let (to, new) = (path(dir, n), path(dir, n).with_extension("new"));
    std::fs::write(&new, all)?;
    if to.exists() { std::fs::rename(&to, to.with_extension("before"))?; }
    std::fs::rename(new, to)
}

/// Puts a life aside: it can be had back by hand.
pub fn forget(dir: &Path, n: usize) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path(dir, n).with_extension("before"));
    std::fs::rename(path(dir, n), path(dir, n).with_extension("forgotten"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_life_comes_back_and_a_broken_file_does_no_harm() {
        let dir = std::env::temp_dir().join(format!("coldstart-test-{}", std::process::id()));
        let mut k = Kept { life: Life::new("ROWAN"), world: WorldSave { seed: 5, ..WorldSave::default() } };
        write(&dir, 0, &k).unwrap();
        k.life.level = 7;
        write(&dir, 0, &k).unwrap();
        assert_eq!(read(&dir, 0).map(|k| (k.life.level, k.world.seed)), Some((7, 5)));
        // Cut off in the middle: the one before it is still there.
        std::fs::write(path(&dir, 0), b"COLD\x01\0\0\0rubbish").unwrap();
        assert_eq!(read(&dir, 0).map(|k| k.life.level), Some(1));
        assert!(read(&dir, 3).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
