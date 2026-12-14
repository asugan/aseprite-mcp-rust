use super::*;
use std::{
    fs::{self, File},
    io::{Read, Seek, Write},
    process::{Command, Stdio},
    time::{Duration, SystemTime},
};
use tempfile::TempDir;
use wait_timeout::ChildExt;

pub fn check_path(s: &str) -> Result<()> {
    ensure!(
        !s.is_empty() && !s.contains('\0') && !s.split(['/', '\\']).any(|c| c == ".."),
        "Invalid filename: parent directory traversal not allowed"
    );
    Ok(())
}
pub fn key(s: &str) -> Result<PathBuf> {
    let p = std::path::absolute(s)?;
    Ok(p.canonicalize().unwrap_or(p))
}
pub fn path(p: &Path) -> Result<&str> {
    p.to_str().context("Invalid UTF-8 path")
}
pub fn is_sprite(p: &Path) -> bool {
    p.extension()
        .is_some_and(|v| v.eq_ignore_ascii_case("ase") || v.eq_ignore_ascii_case("aseprite"))
}
pub fn header(p: &Path) -> Result<[i64; 3]> {
    let mut f = File::open(p)?;
    let mut buf = [0; 12];
    f.read_exact(&mut buf).context("Missing sprite header")?;
    let word = |i: usize| u16::from_le_bytes([buf[i], buf[i + 1]]) as i64;
    let info = [word(8), word(10), word(6)];
    ensure!(
        word(4) == 0xa5e0
            && !info.contains(&0)
            && u32::from_le_bytes(buf[..4].try_into()?) as u64 == f.metadata()?.len(),
        "Invalid or incomplete Aseprite file"
    );
    Ok(info)
}
#[derive(PartialEq)]
pub struct Revision {
    len: u64,
    modified: SystemTime,
    #[cfg(unix)]
    id: (u64, u64, i64, i64),
}
pub fn revision(p: &Path) -> Result<Option<Revision>> {
    let m = match p.symlink_metadata() {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    ensure!(
        m.is_file(),
        "Refusing to replace symlink or non-file: {}",
        p.display()
    );
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Ok(Some(Revision {
        len: m.len(),
        modified: m.modified()?,
        #[cfg(unix)]
        id: (m.dev(), m.ino(), m.ctime(), m.ctime_nsec()),
    }))
}
// Keep the staging directory on the target filesystem until publication.
pub struct Stage {
    pub dest: PathBuf,
    pub tmp: PathBuf,
    before: Option<Revision>,
    _dir: TempDir,
}
impl Stage {
    pub fn new(dest: impl AsRef<Path>, overwrite: bool) -> Result<Self> {
        let dest = std::path::absolute(dest)?;
        let before = revision(&dest)?;
        ensure!(
            overwrite || before.is_none(),
            "Output already exists: {}",
            dest.display()
        );
        let parent = dest.parent().context("Invalid destination")?;
        fs::create_dir_all(parent)?;
        let dir = tempfile::Builder::new()
            .prefix(".ase-stage-")
            .tempdir_in(parent)?;
        let tmp = dir.path().join(dest.file_name().context("Invalid output")?);
        Ok(Self {
            dest,
            tmp,
            before,
            _dir: dir,
        })
    }
    pub fn publish(self) -> Result<()> {
        ensure!(
            self.tmp.is_file() && self.tmp.metadata()?.len() > 0,
            "Failed: no output produced"
        );
        if is_sprite(&self.dest) {
            header(&self.tmp)?;
        }
        if self.before.is_some() {
            fs::set_permissions(&self.tmp, self.dest.metadata()?.permissions())?;
            ensure!(
                self.before == revision(&self.dest)?,
                "File changed during operation; refusing to overwrite it"
            );
            fs::rename(self.tmp, self.dest)?;
        } else {
            fs::hard_link(self.tmp, self.dest)?;
        }
        Ok(())
    }
}
fn timeout(setting: Option<&str>) -> f64 {
    setting
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| *v > 0. && v.is_finite() && *v <= 86400.)
        .unwrap_or(60.)
}
pub fn command(args: &[&str]) -> Result<String> {
    let secs = timeout(std::env::var("ASEPRITE_TIMEOUT_SECONDS").ok().as_deref());
    // Separate files avoid deadlock even if the child fills stderr while printing a large frame.
    let mut out = tempfile::tempfile()?;
    let mut err = tempfile::tempfile()?;
    let mut child =
        Command::new(std::env::var_os("ASEPRITE_PATH").unwrap_or_else(|| "aseprite".into()))
            .args(args)
            .stdin(Stdio::null())
            .stdout(out.try_clone()?)
            .stderr(err.try_clone()?)
            .spawn()
            .context("Failed to launch Aseprite")?;
    let Some(status) = child.wait_timeout(Duration::from_secs_f64(secs))? else {
        let _ = child.kill();
        child.wait()?;
        bail!(
            "Aseprite did not finish within {secs}s and was stopped. Set ASEPRITE_TIMEOUT_SECONDS to allow longer runs."
        )
    };
    let read = |f: &mut File| -> Result<String> {
        f.rewind()?;
        let mut b = Vec::new();
        const MAX_OUTPUT: u64 = 64 * 1024 * 1024;
        f.take(MAX_OUTPUT + 1).read_to_end(&mut b)?;
        ensure!(
            b.len() as u64 <= MAX_OUTPUT,
            "Aseprite output exceeded 64 MiB; request a smaller region"
        );
        Ok(String::from_utf8_lossy(&b).into_owned())
    };
    let output = read(&mut out)?;
    if !status.success() {
        bail!("Failed: Aseprite {status}: {} {output}", read(&mut err)?)
    }
    Ok(output)
}
pub fn execute(file: &str, script: &str, checked: bool) -> Result<String> {
    let mut tmp = tempfile::Builder::new().suffix(".lua").tempfile()?;
    if checked {
        writeln!(
            tmp,
            "local ok,err=pcall(function()\n{script}\nend)\nif not ok then print('ERROR:'..tostring(err)) end"
        )?;
    } else {
        tmp.write_all(script.as_bytes())?;
    }
    let mut args = vec!["--batch"];
    let input;
    if !file.is_empty() {
        ensure!(Path::new(file).is_file(), "File {file} not found");
        input = std::path::absolute(file)?;
        args.push(path(&input)?);
    }
    args.extend(["--script", path(tmp.path())?]);
    let output = command(&args)?;
    if checked && let Some(e) = output.lines().find_map(|l| l.strip_prefix("ERROR:")) {
        bail!("Failed: {e}")
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_settings() {
        for setting in [
            None,
            Some("0"),
            Some("-3"),
            Some("soon"),
            Some("inf"),
            Some("nan"),
        ] {
            assert_eq!(timeout(setting), 60.);
        }
        assert_eq!(timeout(Some("5")), 5.);
        assert_eq!(timeout(Some("0.5")), 0.5);
    }

    #[test]
    fn invalid_staged_sprite_does_not_replace_original() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("sprite.aseprite");
        fs::write(&file, b"original")?;
        let stage = Stage::new(&file, true)?;
        fs::write(&stage.tmp, b"truncated")?;
        assert!(stage.publish().is_err());
        assert_eq!(fs::read(file)?, b"original");
        Ok(())
    }

    #[test]
    fn concurrent_create_and_edit_are_not_clobbered() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("asset.json");
        for overwrite in [false, true] {
            let stage = Stage::new(&file, overwrite)?;
            fs::write(&stage.tmp, b"ours")?;
            let other = if overwrite { "edited" } else { "new" };
            fs::write(&file, other)?;
            assert!(stage.publish().is_err());
            assert_eq!(fs::read_to_string(&file)?, other);
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn symlink_is_not_an_output() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(tmp.path().join("other"), &link)?;
        assert!(Stage::new(link, true).is_err());
        Ok(())
    }
}
