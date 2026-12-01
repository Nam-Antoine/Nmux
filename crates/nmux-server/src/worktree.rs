use std::path::{Path, PathBuf};

use nmux_proto::Worktree;

use crate::git::Repo;
use crate::remote;

pub fn root(env: &std::collections::BTreeMap<String, String>) -> Option<PathBuf> {
    let var = |name: &str| env.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v).filter(|v| !v.is_empty());
    Some(PathBuf::from(var("USERPROFILE").or_else(|| var("HOME"))?).join(".nmux").join("worktrees"))
}

fn native(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\")
    } else {
        path.to_string()
    }
}

pub fn same_path(a: &str, b: &str) -> bool {
    let plain = |p: &str| {
        let p = p.replace('\\', "/");
        let p = p.trim_end_matches('/').to_string();
        if cfg!(windows) {
            p.to_lowercase()
        } else {
            p
        }
    };
    plain(a) == plain(b)
}

pub fn read_list(text: &str) -> Vec<Worktree> {
    let mut list: Vec<Worktree> = Vec::new();
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            list.push(Worktree { path: native(path), branch: None, main: list.is_empty() });
        } else if let (Some(branch), Some(last)) = (line.strip_prefix("branch "), list.last_mut()) {
            last.branch = Some(branch.strip_prefix("refs/heads/").unwrap_or(branch).to_string());
        }
    }
    list
}

pub fn valid_ref(name: &str) -> Result<&str, String> {
    let bad = name.is_empty()
        || name.len() > 200
        || name.starts_with(['-', '/', '.'])
        || name.ends_with(['/', '.'])
        || name.ends_with(".lock")
        || name.contains("..")
        || name.contains("//")
        || name.contains("@{")
        || name.chars().any(|c| c.is_whitespace() || c.is_control() || "~^:?*[\\".contains(c));
    if bad {
        Err(format!("\"{name}\" is not a valid branch name"))
    } else {
        Ok(name)
    }
}

pub fn slug(branch: &str) -> String {
    branch.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '-' }).collect()
}

impl Repo<'_> {
    fn git(&self, args: &[&str], failed: &str) -> Result<String, String> {
        if self.target.is_some() {
            return Err("worktrees on another machine are not supported yet".into());
        }
        let out = self.local(args)?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(remote::last_line(&out.stderr, failed))
        }
    }

    pub fn worktrees(&self) -> Result<Vec<Worktree>, String> {
        Ok(read_list(&self.git(&["worktree", "list", "--porcelain"], "this folder is not a git repository")?))
    }

    pub fn add_worktree(&self, branch: &str, base: Option<&str>, root: &Path) -> Result<String, String> {
        let branch = valid_ref(branch.trim())?;
        let base = base.map(str::trim).filter(|b| !b.is_empty()).map(valid_ref).transpose()?;
        let list = self.worktrees()?;
        if let Some(open) = list.iter().find(|w| w.branch.as_deref() == Some(branch)) {
            return Ok(open.path.clone());
        }
        let main = list.first().ok_or("this folder is not a git repository")?;
        let repo = Path::new(&main.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "repo".into());
        let dest = root.join(slug(&repo)).join(slug(branch));
        if dest.exists() {
            return Err(format!("{} already exists", dest.display()));
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("could not create {}: {e}", parent.display()))?;
        }
        let dest = dest.to_string_lossy().into_owned();
        let exists = self.local(&["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")])?.status.success();
        let mut args = vec!["worktree", "add"];
        if exists {
            args.extend([dest.as_str(), branch]);
        } else {
            args.extend(["-b", branch, dest.as_str()]);
            args.extend(base);
        }
        self.git(&args, "git could not add the worktree")?;
        Ok(dest)
    }

    pub fn remove_worktree(&self, path: &str, force: bool) -> Result<(), String> {
        let list = self.worktrees()?;
        let found = list.iter().find(|w| same_path(&w.path, path)).ok_or("that folder is not a worktree of this repository")?;
        if found.main {
            return Err("the main checkout cannot be removed".into());
        }
        let mut args = vec!["worktree", "remove"];
        if force {
            args.push("--force");
        }
        args.push(&found.path);
        self.git(&args, "git could not remove the worktree").map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_worktree_is_the_main_checkout() {
        let list = read_list("worktree /w/app\nHEAD abc\nbranch refs/heads/main\n\nworktree /w/trees/app/fix-x\nHEAD def\nbranch refs/heads/fix/x\n\nworktree /w/trees/app/old\nHEAD 123\ndetached\n");
        let seen: Vec<(String, Option<&str>, bool)> = list.iter().map(|w| (w.path.replace('\\', "/"), w.branch.as_deref(), w.main)).collect();
        assert_eq!(
            seen,
            vec![("/w/app".to_string(), Some("main"), true), ("/w/trees/app/fix-x".to_string(), Some("fix/x"), false), ("/w/trees/app/old".to_string(), None, false)]
        );
    }

    #[test]
    fn branch_names_cannot_be_options_or_paths_out() {
        for good in ["fix/login", "v1.2", "feature_x", "origin/main"] {
            assert!(valid_ref(good).is_ok(), "{good}");
        }
        for bad in ["", "-b", "--force", "a b", "../x", "a..b", "x.lock", "/abs", "a:b", "a\\b", "end/", ".hidden", "a@{1}"] {
            assert!(valid_ref(bad).is_err(), "{bad}");
        }
        assert_eq!(slug("fix/login page"), "fix-login-page");
    }

    #[test]
    fn paths_compare_without_caring_about_slashes() {
        assert!(same_path("C:\\w\\app\\", "C:/w/app"));
        assert!(!same_path("/w/app", "/w/app2"));
    }

    #[test]
    fn a_worktree_is_added_listed_and_removed() {
        let env: std::collections::BTreeMap<String, String> = std::env::vars().collect();
        if crate::launch::find_on_path("git", &env).is_none() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let repo_dir = dir.path().join("app");
        std::fs::create_dir(&repo_dir).unwrap();
        let cwd = repo_dir.to_string_lossy().into_owned();
        let repo = Repo { cwd: &cwd, target: None, env: &env };
        for args in [&["init", "-q", "-b", "main"][..], &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "--allow-empty", "-m", "first"]] {
            assert!(repo.local(args).unwrap().status.success(), "{args:?}");
        }
        let root = dir.path().join("trees");
        let path = repo.add_worktree("fix/login", None, &root).unwrap();
        assert!(Path::new(&path).join(".git").exists());
        assert!(path.replace('\\', "/").ends_with("trees/app/fix-login"), "{path}");
        assert_eq!(repo.add_worktree("fix/login", None, &root).unwrap().replace('\\', "/").to_lowercase(), path.replace('\\', "/").to_lowercase(), "an open branch is reused");
        let list = repo.worktrees().unwrap();
        assert_eq!(list.iter().map(|w| w.branch.as_deref()).collect::<Vec<_>>(), [Some("main"), Some("fix/login")]);
        assert!(repo.remove_worktree(&list[0].path, false).is_err(), "the main checkout stays");
        std::fs::write(Path::new(&path).join("note.txt"), "x").unwrap();
        assert!(repo.remove_worktree(&path, false).is_err(), "unsaved work needs force");
        repo.remove_worktree(&path, true).unwrap();
        assert_eq!(repo.worktrees().unwrap().len(), 1);
        assert!(repo.local(&["rev-parse", "--verify", "--quiet", "refs/heads/fix/login"]).unwrap().status.success(), "the branch is kept");
    }
}
