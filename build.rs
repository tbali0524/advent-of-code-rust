// Build script to generate symlinks to agents skills

use std::fs;
use std::path::Path;

fn main() {
    // Re-run only if the canonical skills directory changes
    println!("cargo:rerun-if-changed=.agents/skills");
    let source = Path::new(".agents/skills");
    if !source.exists() {
        return;
    }
    let targets = [".claude/skills", ".github/skills", ".gemini/skills"];
    for target_str in targets {
        let target = Path::new(target_str);
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        // Remove existing symlink or stale copied directory
        if target.is_symlink() || target.is_file() {
            let _ = fs::remove_file(target);
        } else if target.exists() {
            let _ = fs::remove_dir_all(target);
        }
        #[cfg(unix)]
        {
            // Relative symlink from e.g. .claude/skills -> ../.agents/skills
            let _ = std::os::unix::fs::symlink("../.agents/skills", target);
        }
        #[cfg(windows)]
        {
            // Try symlink first (works if Windows Developer Mode is enabled),
            // otherwise fall back to a recursive copy so builds never fail.
            if std::os::windows::fs::symlink_dir(r"..\.agents\skills", target).is_err() {
                let _ = copy_dir_recursive(source, target);
            }
        }
    }
}

#[cfg(windows)]
fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &dst_path)?;
        } else {
            fs::copy(entry.path(), dst_path)?;
        }
    }
    Ok(())
}
