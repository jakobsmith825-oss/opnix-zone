//! A game as one program of its own: this program, with the project behind it. When it starts
//! and finds one there, it plays that and nothing else.

use oz_lathe::project::{Project, clean};
use std::{fs, io::{self, Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}};

/// The last bytes of a program that carries a game, after how long the game is.
const MARK: &[u8; 8] = b"OZLATHE1";
/// The mark and the length before it.
const TAIL: u64 = 16;

/// Writes the game as a program into the folder for them, and says where. `name` is that of its
/// project folder, so that two games of one title do not become one program.
pub fn export(project: &Project, name: &str) -> io::Result<PathBuf> {
    let home = oz_arcade::save::home().ok_or_else(|| io::Error::other("there is no folder for it"))?.join("programs");
    fs::create_dir_all(&home)?;
    let file = home.join(format!("{}{}", clean(name), std::env::consts::EXE_SUFFIX));
    // (Beside it first: when the disk is full, the one from before is still whole.)
    let part = file.with_extension("part");
    write(&std::env::current_exe()?, project, &part)?;
    fs::rename(&part, &file)?;
    Ok(file)
}

fn write(program: &Path, project: &Project, to: &Path) -> io::Result<()> {
    let mut bytes = fs::read(program)?;
    // (Made by a program that carries a game itself: that one stays behind.)
    if let Some(from) = begins(&mut io::Cursor::new(&bytes))? {
        bytes.truncate(from as usize);
    }
    let pack = project.pack();
    let mut out = fs::File::create(to)?;
    out.write_all(&bytes)?;
    out.write_all(&pack)?;
    out.write_all(&(pack.len() as u64).to_le_bytes())?;
    out.write_all(MARK)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(to, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// Where the game begins in a program that carries one.
fn begins(file: &mut (impl Read + Seek)) -> io::Result<Option<u64>> {
    let long = file.seek(SeekFrom::End(0))?;
    if long < TAIL {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(long - TAIL))?;
    let mut tail = [0; TAIL as usize];
    file.read_exact(&mut tail)?;
    let size = u64::from_le_bytes(tail[..8].try_into().unwrap_or_default());
    Ok((&tail[8..] == MARK).then(|| (long - TAIL).checked_sub(size)).flatten())
}

/// The game a program carries.
fn read(program: &Path) -> io::Result<Option<Project>> {
    let mut file = fs::File::open(program)?;
    let Some(from) = begins(&mut file)? else { return Ok(None) };
    let long = file.seek(SeekFrom::End(0))? - TAIL - from;
    file.seek(SeekFrom::Start(from))?;
    let mut pack = vec![0; long as usize];
    file.read_exact(&mut pack)?;
    Ok(Project::unpack(&pack))
}

/// The game this program carries, if it does.
pub fn carried() -> Option<Project> {
    std::env::current_exe().ok().and_then(|p| read(&p).ok().flatten())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_carries_a_game_and_only_the_last_one() {
        let dir = std::env::temp_dir().join(format!("oz_lathe_export_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (bare, one, two) = (dir.join("bare"), dir.join("one"), dir.join("two"));
        fs::write(&bare, b"not really a program, but long enough").unwrap();
        assert!(read(&bare).unwrap().is_none());
        write(&bare, &Project::fresh("ONE"), &one).unwrap();
        write(&one, &Project::fresh("TWO"), &two).unwrap();
        assert_eq!(read(&one).unwrap().unwrap().about.title, "ONE");
        assert_eq!(read(&two).unwrap().unwrap().about.title, "TWO");
        assert!(fs::metadata(&two).unwrap().len() < fs::metadata(&one).unwrap().len() * 3 / 2);
        fs::remove_dir_all(&dir).unwrap();
    }
}
