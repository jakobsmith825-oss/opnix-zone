//! A game as one program of its own: gos-engine itself, with the project behind it. When it starts and
//! finds one there, it plays that and nothing else.
//!
//! So a game for Windows needs nothing but gos-engine for Windows, whatever computer it is made on, and
//! the same goes for an AppImage. That program is looked for beside this one and in a folder of its
//! own, or fetched from where gos-engine is published.

use gos_core::project::{Project, VERSION, clean};
use oz_net::fetch::Fetch;
use std::{fs, io::{self, Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}, sync::{Arc, Mutex}};

/// The last bytes of a program that carries a game, after how long the game is.
const MARK: &[u8; 8] = b"OZGOSEN1";
/// The mark and the length before it.
const TAIL: u64 = 16;
/// Stands in every gos-engine, for others to see which files it can play: this, four digits, `;`.
/// (An AppImage is squeezed together, so `packaging/build-appimage.sh` writes it behind that once more.)
const FITS: &[u8] = b"GOS-PLAYS-FILE:";
/// How many digits follow it.
const DIGITS: usize = 4;
/// [`FITS`] with the number of this program.
#[used]
static PLAYS: [u8; FITS.len() + DIGITS + 1] = {
    let mut out = [b';'; FITS.len() + DIGITS + 1];
    let mut i = 0;
    while i < FITS.len() {
        out[i] = FITS[i];
        i += 1;
    }
    let (mut n, mut d) = (VERSION, DIGITS);
    while d > 0 {
        d -= 1;
        out[FITS.len() + d] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    out
};
/// Where gos-engine is published.
const PUBLISHED: &str = "https://github.com/pyrotek45/opnix-zone/releases/latest/download/";

/// What a game can be made into.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    /// A program for a computer like this one.
    Here,
    /// An `.exe`.
    Windows,
    /// An `.AppImage`, for any Linux.
    Linux,
}

impl Target {
    /// All of them.
    pub const ALL: [Target; 3] = [Target::Here, Target::Windows, Target::Linux];

    /// Its name.
    pub fn title(self) -> &'static str {
        match self {
            Target::Here => "This computer",
            Target::Windows => "Windows",
            Target::Linux => "Linux",
        }
    }
    /// What it is and for whom.
    pub fn about(self) -> &'static str {
        match self {
            Target::Here => "A program for computers like this one",
            Target::Windows => "An .exe for Windows 10 and later. Nothing to install",
            Target::Linux => "An .AppImage, one file for any Linux and the Steam Deck",
        }
    }
    /// The one with that name on the command line.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "here" => Some(Target::Here),
            "windows" | "exe" => Some(Target::Windows),
            "linux" | "appimage" => Some(Target::Linux),
            _ => None,
        }
    }
    /// The gos-engine it is made from, under the name it is published by.
    fn base_name(self) -> Option<&'static str> {
        match self {
            Target::Here => None,
            Target::Windows => Some("GosEngine.exe"),
            Target::Linux => Some("GosEngine-x86_64.AppImage"),
        }
    }
    /// What the name of such a file ends with.
    fn ending(self) -> &'static str {
        match self {
            Target::Here => std::env::consts::EXE_SUFFIX,
            Target::Windows => ".exe",
            Target::Linux => "-x86_64.AppImage",
        }
    }

    /// The gos-engine for it, if it is on this computer and as new as this one.
    pub fn base(self) -> Option<PathBuf> {
        let Some(name) = self.base_name() else { return std::env::current_exe().ok() };
        let mut places = vec![folder("bases")?.join(name)];
        if self == Target::Linux {
            places.extend(image());
        }
        if let Ok(own) = std::env::current_exe() {
            if self == Target::Windows && cfg!(windows) {
                return Some(own);
            }
            // Beside this program (and the folder its AppImage lies in), or where `packaging/` puts what it builds.
            places.extend(own.parent().map(|p| p.join(name)));
            places.extend(own.ancestors().skip(1).take(4).map(|p| p.join("dist").join(name)));
        }
        places.extend(image().and_then(|i| Some(i.parent()?.join(name))));
        places.into_iter().find(|p| fits(p) == Some(VERSION))
    }

    /// Begins to fetch the gos-engine for it from where that is published.
    pub fn fetch(self) -> Option<Fetch> {
        let name = self.base_name()?;
        Some(Fetch::begin(&format!("{PUBLISHED}{name}"), &folder("bases")?.join(name)))
    }
}

/// A folder of the desk; the same one when asked from the command line, where no desk is open.
fn folder(name: &str) -> Option<PathBuf> {
    crate::player::move_in();
    Some(oz_arcade::save::home()?.with_file_name(crate::player::ID).join(name))
}
/// Where programs that were made are.
pub fn programs() -> Option<PathBuf> {
    folder("programs")
}
/// Where a gos-engine for another system can be put by hand.
pub fn bases() -> Option<PathBuf> {
    folder("bases")
}

/// The AppImage this program runs from, if it does. (What another AppImage started inherits its
/// variables, so it has to be the one we are in.)
fn image() -> Option<PathBuf> {
    let (file, inside) = (std::env::var_os("APPIMAGE")?, std::env::var_os("APPDIR")?);
    std::env::current_exe().ok()?.starts_with(&inside).then(|| PathBuf::from(file))
}

/// Which files a gos-engine can play, if it is one.
fn fits(program: &Path) -> Option<u16> {
    /// Read in pieces of this many bytes, each beginning with the end of the last.
    const PIECE: usize = 1 << 20;
    let mut file = fs::File::open(program).ok()?;
    let long = PLAYS.len();
    let mut piece = vec![0; PIECE + long];
    let (mut held, mut found) = (0, None);
    loop {
        let n = file.read(&mut piece[held..]).ok()?;
        if n == 0 {
            return found;
        }
        let full = held + n;
        for at in memchr::memmem::find_iter(&piece[..full], FITS) {
            // (The words also stand where they are looked for, without a number.)
            if let Some([number @ .., b';']) = piece[..full].get(at + FITS.len()..at + long)
                && let Some(n) = std::str::from_utf8(number).ok().and_then(|n| n.parse().ok())
            {
                found = Some(n);
            }
        }
        held = full.min(long - 1);
        piece.copy_within(full - held..full, 0);
    }
}

/// Writes the game as a program into the folder for them, and says where. `name` is that of its
/// project folder, so that two games of one title do not become one program.
pub fn export(project: &Project, name: &str, target: Target) -> io::Result<PathBuf> {
    let home = programs().ok_or_else(|| io::Error::other("there is no folder for it"))?;
    fs::create_dir_all(&home)?;
    let base = target.base().ok_or_else(|| io::Error::other(format!("there is no gos-engine for {} here", target.title())))?;
    let file = home.join(format!("{}{}", clean(name), target.ending()));
    // (Beside it first: when the disk is full, the one from before is still whole.)
    let part = home.join(format!("{}{}.part", clean(name), target.ending()));
    write(&base, project, &part)?;
    fs::rename(&part, &file)?;
    Ok(file)
}

/// A program that is being written, on a thread of its own: it is a large file.
pub struct Making(Arc<Mutex<Option<Result<PathBuf, String>>>>);

impl Making {
    /// Begins.
    pub fn begin(project: Arc<Project>, name: String, target: Target) -> Self {
        let out = Arc::new(Mutex::new(None));
        let end = out.clone();
        std::thread::spawn(move || {
            let made = export(&project, &name, target).map_err(|e| e.to_string());
            if let Ok(mut e) = end.lock() {
                *e = Some(made);
            }
        });
        Self(out)
    }
    /// Where it is, or what went wrong, once it is over.
    pub fn end(&self) -> Option<Result<PathBuf, String>> {
        self.0.lock().ok()?.clone()
    }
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
    image().into_iter().chain(std::env::current_exe().ok()).find_map(|p| read(&p).ok().flatten())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_carries_a_game_and_only_the_last_one() {
        let dir = std::env::temp_dir().join(format!("gos_engine_export_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (bare, one, two) = (dir.join("bare"), dir.join("one"), dir.join("two"));
        fs::write(&bare, b"not really a program, but long enough").unwrap();
        assert!(read(&bare).unwrap().is_none());
        write(&bare, &Project::fresh("ONE"), &one).unwrap();
        write(&one, &Project::fresh("TWO"), &two).unwrap();
        assert_eq!(read(&one).unwrap().unwrap().about.title, "ONE");
        assert_eq!(read(&two).unwrap().unwrap().about.title, "TWO");
        assert!(fs::metadata(&two).unwrap().len() < fs::metadata(&one).unwrap().len() * 3 / 2);
        // What a gos-engine can play is still told by one that carries a game.
        let engine = dir.join("engine");
        fs::write(&engine, [&vec![7; (1 << 20) - 5][..], FITS, b"no", &PLAYS, b"and more"].concat()).unwrap();
        write(&engine, &Project::fresh("THREE"), &two).unwrap();
        assert_eq!((fits(&bare), fits(&engine), fits(&two)), (None, Some(VERSION), Some(VERSION)));
        fs::remove_dir_all(&dir).unwrap();
    }
}
