use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

struct Repo {
    name: &'static str,
    git: &'static str,
    rev: &'static str,
}

fn main() -> std::io::Result<()> {
    let repos = vec![
        Repo {
            name: "zed",
            git: "https://github.com/zed-industries/zed.git",
            rev: "b45534afa644055160a4ee60ee08fa4e2f5a3445",
        },
        Repo {
            name: "gpui-component",
            git: "https://github.com/longbridge/gpui-component.git",
            rev: "311c7e0d104d817ed1ac9a1c7542d508df32f7cf",
        },
    ];

    let remote_dir = Path::new("remote");
    if !remote_dir.exists() {
        fs::create_dir_all(remote_dir)?;
    }

    let current_dir = env::current_dir()?;

    for repo in repos {
        let repo_path = remote_dir.join(repo.name);
        if !repo_path.exists() {
            fs::create_dir_all(&repo_path)?;
        }
        env::set_current_dir(&repo_path)?;

        let current_rev = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();

        if current_rev != repo.rev {
            for entry in fs::read_dir(".")? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    fs::remove_dir_all(path)?;
                } else {
                    fs::remove_file(path)?;
                }
            }

            run_git(&["init"]);
            run_git(&["remote", "add", "origin", repo.git]);
            run_git(&["fetch", "--depth", "1", "origin", repo.rev]);
            run_git(&["checkout", "FETCH_HEAD"]);
        }

        env::set_current_dir(&current_dir)?;
    }

    copy_recursive("override", "remote")?;

    Ok(())
}

fn run_git(args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .status()
        .expect("Failed to execute git command");

    if !status.success() {
        eprintln!("Git command failed: git {:?}", args);
    }
}

fn copy_recursive(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_recursive(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}
