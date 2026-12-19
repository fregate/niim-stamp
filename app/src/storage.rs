use super::{Path, PathBuf, PLUGIN, ROOT};
use std::{fs, io, process::Command};

pub fn data_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support/Оттиск"))
        .unwrap_or_else(|| PathBuf::from(ROOT))
}

pub fn prepare() -> io::Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    let old = Path::new(ROOT).join("gallery");
    if std::env::var_os("HOME").is_some_and(|home| old.starts_with(home)) {
        migrate(&old, &dir)?;
    }
    Ok(())
}

// The old gallery contains one directory per image hash. Never replace
// an existing library, follow links, or include personal files in the app.
fn migrate(old: &Path, dir: &Path) -> io::Result<()> {
    let dest = dir.join("gallery");
    if dest.try_exists()? || !old.is_dir() || old.is_symlink() {
        return Ok(());
    }
    let stage = dir.join(format!(".gallery-{}", std::process::id()));
    fs::create_dir(&stage)?;
    let result = (|| {
        for entry in fs::read_dir(old)? {
            let folder = entry?;
            if !folder.file_type()?.is_dir() {
                continue;
            }
            let target = stage.join(folder.file_name());
            for item in fs::read_dir(folder.path())? {
                let item = item?;
                if item.file_type()?.is_file()
                    && item.path().extension().is_some_and(|x| x == "png")
                {
                    fs::create_dir_all(&target)?;
                    fs::copy(item.path(), target.join(item.file_name()))?;
                }
            }
        }
        fs::rename(&stage, &dest)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(stage);
    }
    result
}

pub fn install_service() -> io::Result<()> {
    // macOS may move a workflow during installation. Keep signed resources intact.
    let exe = std::env::current_exe()?;
    let resources = exe
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("Нет ресурсов приложения"))?
        .join("Resources");
    let workflow = data_dir().join(PLUGIN);
    let contents = workflow.join("Contents");
    fs::create_dir_all(&contents)?;
    for (from, to) in [
        ("Service.plist", "Info.plist"),
        ("Service.wflow", "document.wflow"),
    ] {
        fs::copy(resources.join(from), contents.join(to))?;
    }
    if Command::new("/usr/bin/open")
        .arg(workflow)
        .status()?
        .success()
    {
        Ok(())
    } else {
        Err(io::Error::other("Не удалось открыть службу"))
    }
}

// Older Quick Actions explicitly open the build in the workspace.
pub fn forward_old_action() -> bool {
    let installed = Path::new("/Applications/Оттиск.app");
    std::env::current_exe().is_ok_and(|exe| exe.starts_with(Path::new(ROOT).join("Оттиск.app")))
        && installed.join("Contents/MacOS/labeldesk").is_file()
        && Command::new("/usr/bin/open")
            .arg("-n")
            .arg(installed)
            .args(["--args", "--paste"])
            .status()
            .is_ok_and(|s| s.success())
}

#[test]
fn gallery_moves_once_without_overwriting_or_following_links() {
    let base = Path::new(ROOT).join(format!("target/gallery-test-{}", std::process::id()));
    let old = base.join("old");
    let entry = old.join("123");
    fs::create_dir_all(&entry).unwrap();
    fs::write(entry.join("art.png"), b"original").unwrap();
    std::os::unix::fs::symlink(entry.join("art.png"), entry.join("link.png")).unwrap();
    migrate(&old, &base).unwrap();
    assert!(!base.join("gallery/123/link.png").exists());
    fs::write(entry.join("art.png"), b"modified").unwrap();
    migrate(&old, &base).unwrap();
    assert_eq!(
        fs::read(base.join("gallery/123/art.png")).unwrap(),
        b"original"
    );
    fs::remove_dir_all(base).unwrap();
}
