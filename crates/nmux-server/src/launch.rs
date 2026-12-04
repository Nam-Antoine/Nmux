use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nmux_core::PaneId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub file: String,
    pub args: Vec<String>,
}

type Env = BTreeMap<String, String>;

fn env_get<'a>(env: &'a Env, key: &str) -> Option<&'a str> {
    env.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
}

pub fn find_on_path(name: &str, env: &Env) -> Option<PathBuf> {
    let path = env_get(env, "PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        env_get(env, "PATHEXT").unwrap_or(".EXE;.CMD;.BAT;.COM").split(';').map(str::to_lowercase).collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(path) {
        for ext in &exts {
            let candidate = dir.join(format!("{name}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn claude_bin(env: &Env) -> String {
    find_on_path("claude", env)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| if cfg!(windows) { "claude.exe".into() } else { "claude".into() })
}

fn is_cmd_shim(bin: &str) -> bool {
    let lower = bin.to_lowercase();
    cfg!(windows) && (lower.ends_with(".cmd") || lower.ends_with(".bat"))
}

fn claude_binary(bin: String, args: Vec<String>, env: &Env) -> Launch {
    if is_cmd_shim(&bin) {
        let comspec = env_get(env, "COMSPEC").unwrap_or("cmd.exe").to_string();
        let mut all = vec!["/d".to_string(), "/c".to_string(), bin];
        all.extend(args);
        return Launch { file: comspec, args: all };
    }
    Launch { file: bin, args }
}

const SKIP_PERMISSIONS_FLAG: &str = "--dangerously-skip-permissions";

pub struct ClaudeOptions<'a> {
    pub session_id: &'a str,
    pub resume: bool,
    pub extra_args: &'a [String],
    pub skip_permissions: bool,
    pub teleport: Option<&'a str>,
}

pub fn claude(opts: ClaudeOptions, env: &Env) -> Launch {
    let mut args: Vec<String> = Vec::new();
    if opts.resume {
        args.extend(["--resume".to_string(), opts.session_id.to_string()]);
    } else {
        if let Some(id) = opts.teleport {
            args.extend(["--teleport".to_string(), id.to_string()]);
        }
        args.extend(["--session-id".to_string(), opts.session_id.to_string()]);
    }
    if opts.skip_permissions {
        args.push(SKIP_PERMISSIONS_FLAG.to_string());
    }
    args.extend(opts.extra_args.iter().filter(|a| !(opts.skip_permissions && *a == SKIP_PERMISSIONS_FLAG)).cloned());
    claude_binary(claude_bin(env), args, env)
}

pub fn cloud(task: &str, extra_args: &[String], env: &Env) -> Launch {
    let bin = claude_bin(env);
    let task: String = if is_cmd_shim(&bin) {
        task.chars().map(|c| if matches!(c, '"' | '%' | '\r' | '\n') { ' ' } else { c }).collect()
    } else {
        task.to_string()
    };
    let mut args = vec!["--cloud".to_string(), task];
    args.extend(extra_args.iter().cloned());
    claude_binary(bin, args, env)
}

pub fn shell(env: &Env) -> Launch {
    if cfg!(windows) {
        let file = find_on_path("pwsh", env)
            .or_else(|| find_on_path("powershell", env))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "powershell.exe".into());
        Launch { file, args: vec!["-NoLogo".into()] }
    } else {
        Launch { file: env_get(env, "SHELL").unwrap_or("/bin/bash").to_string(), args: vec!["-l".into()] }
    }
}

pub fn find_agent(label: &str, env: &Env) -> Option<PathBuf> {
    let mut env = env.clone();
    if cfg!(windows) {
        env.retain(|k, _| !k.eq_ignore_ascii_case("PATHEXT"));
        env.insert("PATHEXT".into(), ".EXE;.CMD;.BAT;.COM".into());
    }
    nmux_core::agents::commands(label).iter().filter(|name| !name.starts_with('.')).find_map(|name| find_on_path(name, &env))
}

fn ps_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

fn sh_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

pub fn shell_running(program: &Path, args: &[String], env: &Env) -> Launch {
    let mut launch = shell(env);
    let path = program.to_string_lossy();
    if cfg!(windows) {
        let line = std::iter::once(format!("& {}", ps_quote(&path))).chain(args.iter().map(|a| ps_quote(a))).collect::<Vec<_>>().join(" ");
        launch.args.extend(["-NoExit".to_string(), "-Command".to_string(), line]);
    } else {
        let line = std::iter::once(sh_quote(&path)).chain(args.iter().map(|a| sh_quote(a))).collect::<Vec<_>>().join(" ");
        launch.args = vec!["-l".into(), "-c".into(), format!("{line}; exec {} -l", sh_quote(&launch.file))];
    }
    launch
}

pub fn shell_installing(npm: &Path, package: &str, command: &str, args: &[String], env: &Env) -> Launch {
    let mut launch = shell(env);
    let npm = npm.to_string_lossy();
    if cfg!(windows) {
        let run = std::iter::once(format!("& {}", ps_quote(&format!("{command}.cmd")))).chain(args.iter().map(|a| ps_quote(a))).collect::<Vec<_>>().join(" ");
        let line = format!("& {} install -g {}; if ($LASTEXITCODE -eq 0) {{ {run} }}", ps_quote(&npm), ps_quote(package));
        launch.args.extend(["-NoExit".to_string(), "-Command".to_string(), line]);
    } else {
        let run = std::iter::once(sh_quote(command)).chain(args.iter().map(|a| sh_quote(a))).collect::<Vec<_>>().join(" ");
        let line = format!("{} install -g {} && {run}", sh_quote(&npm), sh_quote(package));
        launch.args = vec!["-l".into(), "-c".into(), format!("{line}; exec {} -l", sh_quote(&launch.file))];
    }
    launch
}

const NESTED_CLAUDE_MARKERS: &[&str] = &[
    "CLAUDECODE",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_BRIDGE_SESSION_ID",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
];

pub fn pane_env(base: &Env, pane: PaneId) -> Env {
    let mut env: Env = base
        .iter()
        .filter(|(k, _)| !NESTED_CLAUDE_MARKERS.contains(&k.as_str()) && !k.starts_with("ELECTRON_"))
        .filter(|(k, _)| !k.starts_with("NMUX_"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    env.insert("TERM".into(), "xterm-256color".into());
    env.insert("COLORTERM".into(), "truecolor".into());
    env.insert("TERM_PROGRAM".into(), "nmux".into());
    env.insert("NMUX_PANE_ID".into(), pane.0.to_string());
    env.insert("TMUX".into(), format!("nmux,{},0", std::process::id()));
    env.insert("TMUX_PANE".into(), format!("%{}", pane.0));
    if let Some(dir) = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_string_lossy().into_owned())) {
        let key = env.keys().find(|k| k.eq_ignore_ascii_case("PATH")).cloned().unwrap_or_else(|| "PATH".into());
        let sep = if cfg!(windows) { ';' } else { ':' };
        let path = env.entry(key).or_default();
        if !path.split(sep).any(|p| p == dir) {
            *path = if path.is_empty() { dir } else { format!("{dir}{sep}{path}") };
        }
    }
    env
}

pub fn beside(name: &str) -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))
}

pub fn offer_tmux() {
    let (Some(nc), Some(tmux)) = (beside("nc"), beside("tmux")) else { return };
    let stamp = |path: &Path| path.metadata().ok().and_then(|m| Some((m.len(), m.modified().ok()?)));
    let fresh = matches!((stamp(&nc), stamp(&tmux)), (Some(nc), Some(tmux)) if nc.0 == tmux.0 && nc.1 <= tmux.1);
    if !fresh {
        let _ = std::fs::copy(&nc, &tmux);
    }
}

pub fn process_env() -> Env {
    std::env::vars().collect()
}

pub fn is_dir(path: &str) -> bool {
    Path::new(path).is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_agent_is_installed_then_started() {
        let launch = shell_installing(Path::new("npm"), "@openai/codex", "codex", &["--yolo".into()], &Env::new());
        if cfg!(windows) {
            assert_eq!(launch.args[1..], ["-NoExit", "-Command", "& 'npm' install -g '@openai/codex'; if ($LASTEXITCODE -eq 0) { & 'codex.cmd' '--yolo' }"]);
        } else {
            assert!(launch.args[2].starts_with("'npm' install -g '@openai/codex' && 'codex' '--yolo'; exec "), "{:?}", launch.args);
        }
    }

    #[test]
    fn an_agent_runs_inside_a_shell_that_stays_open() {
        let launch = shell_running(Path::new(r"C:\bin\it's\codex.cmd"), &["--model".into(), "o3".into()], &Env::new());
        if cfg!(windows) {
            assert_eq!(launch.args[1..], ["-NoExit", "-Command", r"& 'C:\bin\it''s\codex.cmd' '--model' 'o3'"]);
        } else {
            assert!(launch.args[2].ends_with("'--model' 'o3'; exec '/bin/bash' -l"), "{:?}", launch.args);
        }
    }

    fn env() -> Env {
        Env::new()
    }

    fn opts<'a>(resume: bool, teleport: Option<&'a str>, extra: &'a [String], skip: bool) -> ClaudeOptions<'a> {
        ClaudeOptions { session_id: "uuid-1", resume, extra_args: extra, skip_permissions: skip, teleport }
    }

    #[test]
    fn new_resume_and_teleport() {
        assert_eq!(claude(opts(false, None, &[], false), &env()).args, ["--session-id", "uuid-1"]);
        assert_eq!(claude(opts(true, Some("session_x"), &[], false), &env()).args, ["--resume", "uuid-1"]);
        assert_eq!(
            claude(opts(false, Some("session_x"), &[], false), &env()).args,
            ["--teleport", "session_x", "--session-id", "uuid-1"]
        );
    }

    #[test]
    fn skip_permissions_is_added_once() {
        let extra = vec![SKIP_PERMISSIONS_FLAG.to_string(), "--model".to_string(), "opus".to_string()];
        let args = claude(opts(false, None, &extra, true), &env()).args;
        assert_eq!(args, ["--session-id", "uuid-1", SKIP_PERMISSIONS_FLAG, "--model", "opus"]);
        let args = claude(opts(false, None, &extra, false), &env()).args;
        assert_eq!(args.iter().filter(|a| *a == SKIP_PERMISSIONS_FLAG).count(), 1, "kept when the user typed it");
    }

    #[test]
    fn cloud_task_is_one_argument() {
        let l = cloud("Fix \"it\"\nplease", &["--model".to_string()], &env());
        assert_eq!(l.args[0], "--cloud");
        assert_eq!(l.args[1], "Fix \"it\"\nplease");
        assert_eq!(l.args[2], "--model");
    }

    #[test]
    fn nested_claude_markers_are_stripped() {
        let mut base = Env::new();
        base.insert("CLAUDECODE".into(), "1".into());
        base.insert("ANTHROPIC_API_KEY".into(), "k".into());
        base.insert("NMUX_SESSION_ID".into(), "old".into());
        base.insert("ELECTRON_RUN_AS_NODE".into(), "1".into());
        let env = pane_env(&base, PaneId(5));
        assert!(!env.contains_key("CLAUDECODE") && !env.contains_key("NMUX_SESSION_ID"));
        assert!(!env.contains_key("ELECTRON_RUN_AS_NODE"));
        assert_eq!(env["ANTHROPIC_API_KEY"], "k");
        assert_eq!(env["NMUX_PANE_ID"], "5");
        assert_eq!(env["TMUX_PANE"], "%5");
        assert_eq!(env["TERM"], "xterm-256color");
    }
}
