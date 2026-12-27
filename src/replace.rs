//! Writing files without leaving a half-written layout (ADR-023 section 2.9: all files or none).

use crate::identify::OutFile;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Write `text` to `path`, readable by its owner only while it is written, then with the
/// permissions of `like` (the file it replaces), so that a restrictive file never becomes wider.
pub fn write_private(
    path: &std::path::Path,
    text: &[u8],
    like: Option<&std::fs::Metadata>,
) -> Result<(), String> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(path)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let written = file.write_all(text).and_then(|_| file.flush());
    drop(file);
    if let Err(e) = written {
        let _ = std::fs::remove_file(path);
        return Err(format!("cannot write {}: {e}", path.display()));
    }
    if let Some(meta) = like {
        let _ = std::fs::set_permissions(path, meta.permissions());
    }
    Ok(())
}

/// Replace and remove the partition files of a layout directory all or none (see
/// [`replace_partitions_with`]).
pub fn replace_partitions(dir: &Path, files: &[OutFile]) -> Result<(), String> {
    replace_partitions_with(dir, files, &|from, to| fs::rename(from, to))
}

/// Replace and remove the partition files of a layout directory all or none: every new text is
/// staged first; then each file is swapped in with the old one kept aside, and a failure puts
/// every file back as it was. `rename` is the move of one file onto another path.
pub fn replace_partitions_with(
    dir: &Path,
    files: &[OutFile],
    rename: &dyn Fn(&Path, &Path) -> io::Result<()>,
) -> Result<(), String> {
    let pid = std::process::id();
    let aside = |name: &str| dir.join(format!(".{name}.relate-gram-{pid}.bak"));
    let root_meta = fs::metadata(dir.join(crate::layout::ROOT_FILE)).ok();

    let mut staged: Vec<(PathBuf, PathBuf, String)> = Vec::new();
    for f in files {
        if let Some(text) = &f.text {
            let target = dir.join(&f.name);
            let tmp = dir.join(format!(".{}.relate-gram-{pid}.tmp", f.name));
            let like = fs::metadata(&target).ok().or_else(|| root_meta.clone());
            if let Err(e) = write_private(&tmp, text.as_bytes(), like.as_ref()) {
                for (t, _, _) in &staged {
                    let _ = fs::remove_file(t);
                }
                return Err(e);
            }
            staged.push((tmp, target, f.name.clone()));
        }
    }

    // (target, its old content set aside)
    let mut undo: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let result = (|| -> Result<(), String> {
        for (tmp, target, name) in &staged {
            let old = target.exists().then(|| aside(name));
            if let Some(bak) = &old {
                rename(target, bak)
                    .map_err(|e| format!("cannot replace {}: {e}", target.display()))?;
            }
            undo.push((target.clone(), old));
            rename(tmp, target).map_err(|e| format!("cannot write {}: {e}", target.display()))?;
        }
        for f in files.iter().filter(|f| f.text.is_none()) {
            let target = dir.join(&f.name);
            if target.exists() {
                let bak = aside(&f.name);
                rename(&target, &bak)
                    .map_err(|e| format!("cannot remove {}: {e}", target.display()))?;
                undo.push((target, Some(bak)));
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => {
            for (_, old) in &undo {
                if let Some(bak) = old {
                    let _ = fs::remove_file(bak);
                }
            }
            Ok(())
        }
        Err(e) => {
            for (target, old) in undo.iter().rev() {
                let _ = fs::remove_file(target);
                if let Some(bak) = old {
                    let _ = fs::rename(bak, target);
                }
            }
            for (tmp, _, _) in &staged {
                let _ = fs::remove_file(tmp);
            }
            Err(format!("{e}; no file was changed"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("relate-gram-replace-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn out(name: &str, text: Option<&str>) -> OutFile {
        OutFile {
            name: name.to_string(),
            text: text.map(str::to_string),
        }
    }

    fn listing(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    fn setup(name: &str) -> PathBuf {
        let dir = scratch(name);
        fs::write(dir.join("a.gram"), "old a").unwrap();
        fs::write(dir.join("b.gram"), "old b").unwrap();
        fs::write(dir.join("c.gram"), "old c").unwrap();
        dir
    }

    fn files() -> Vec<OutFile> {
        vec![
            out("a.gram", Some("new a")),
            out("d.gram", Some("new d")),
            out("c.gram", None),
        ]
    }

    #[test]
    fn every_replacement_and_removal_is_made() {
        let dir = setup("ok");
        replace_partitions(&dir, &files()).unwrap();
        assert_eq!(fs::read_to_string(dir.join("a.gram")).unwrap(), "new a");
        assert_eq!(fs::read_to_string(dir.join("d.gram")).unwrap(), "new d");
        assert!(!dir.join("c.gram").exists());
        assert_eq!(listing(&dir), ["a.gram", "b.gram", "d.gram"]);
    }

    #[test]
    fn a_failure_at_any_move_puts_every_file_back() {
        // The moves are, in order: a aside, a in, d in, c aside.
        for fail_at in 0..4 {
            let dir = setup(&format!("fail{fail_at}"));
            let calls = Cell::new(0);
            let rename = |from: &Path, to: &Path| {
                let n = calls.get();
                calls.set(n + 1);
                // the moves of the undo are not counted: they use the real rename
                if n == fail_at {
                    return Err(io::Error::other("injected"));
                }
                fs::rename(from, to)
            };
            let err = replace_partitions_with(&dir, &files(), &rename).unwrap_err();
            assert!(err.contains("no file was changed"), "{err}");
            assert_eq!(
                fs::read_to_string(dir.join("a.gram")).unwrap(),
                "old a",
                "{fail_at}"
            );
            assert_eq!(
                fs::read_to_string(dir.join("b.gram")).unwrap(),
                "old b",
                "{fail_at}"
            );
            assert_eq!(
                fs::read_to_string(dir.join("c.gram")).unwrap(),
                "old c",
                "{fail_at}"
            );
            assert_eq!(listing(&dir), ["a.gram", "b.gram", "c.gram"], "{fail_at}");
        }
    }
}
