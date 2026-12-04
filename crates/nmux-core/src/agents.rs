use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;
use serde::Deserialize;

use crate::model::Detected;

pub struct Agent {
    pub label: &'static str,
    pub name: &'static str,
    names: &'static [&'static str],
    manifest: &'static str,
}

macro_rules! agent {
    ($label:literal, $name:literal, $names:expr, $file:literal) => {
        Agent { label: $label, name: $name, names: &$names, manifest: include_str!(concat!("../manifests/", $file)) }
    };
}

pub const AGENTS: &[Agent] = &[
    agent!("amp", "Amp", ["amp", "amp-local"], "amp.toml"),
    agent!("agy", "Antigravity", ["agy", "antigravity", "antigravity-cli"], "antigravity.toml"),
    agent!("cline", "Cline", ["cline", ".cline"], "cline.toml"),
    agent!("codex", "Codex", ["codex"], "codex.toml"),
    agent!("cursor", "Cursor Agent", ["cursor-agent"], "cursor.toml"),
    agent!("devin", "Devin", ["devin", "devin-cli"], "devin.toml"),
    agent!("droid", "Droid", ["droid"], "droid.toml"),
    agent!("gemini", "Gemini CLI", ["gemini"], "gemini.toml"),
    agent!("copilot", "GitHub Copilot", ["copilot", "github-copilot", "ghcs"], "github-copilot.toml"),
    agent!("grok", "Grok", ["grok", "grok-build"], "grok.toml"),
    agent!("hermes", "Hermes", ["hermes", "hermes-agent"], "hermes.toml"),
    agent!("kilo", "Kilo Code", ["kilo", "kilo-code"], "kilo.toml"),
    agent!("kimi", "Kimi Code", ["kimi", "kimi-code"], "kimi.toml"),
    agent!("kiro", "Kiro", ["kiro", "kiro-cli"], "kiro.toml"),
    agent!("letta", "Letta Code", ["letta", "letta-code"], "letta.toml"),
    agent!("maki", "Maki", ["maki"], "maki.toml"),
    agent!("muse", "Muse", ["muse", "muse-code", "muse-cli"], "muse.toml"),
    agent!("opencode", "OpenCode", ["opencode", "opencode2", "open-code"], "opencode.toml"),
    agent!("pi", "Pi", ["pi"], "pi.toml"),
    agent!("qodercli", "Qoder", ["qodercli", "qoderclicn", "qoder", "qodercn"], "qodercli.toml"),
    agent!("qwen", "Qwen Code", ["qwen", "qwen-code"], "qwen.toml"),
];

const PACKAGES: &[(&[&str], &str)] = &[
    (&["@openai", "codex"], "codex"),
    (&["@google", "gemini-cli"], "gemini"),
    (&["@github", "copilot"], "copilot"),
    (&["opencode-ai"], "opencode"),
    (&["@sourcegraph", "amp"], "amp"),
    (&["@qwen-code", "qwen-code"], "qwen"),
    (&["@kilocode", "cli"], "kilo"),
    (&["@earendil-works", "pi-coding-agent"], "pi"),
    (&["@moonshot-ai", "kimi-code"], "kimi"),
    (&["@letta-ai", "letta-code"], "letta"),
];

pub fn name(label: &str) -> Option<&'static str> {
    AGENTS.iter().find(|a| a.label == label).map(|a| a.name)
}

const INSTALLS: &[(&str, &str)] = &[
    ("codex", "@openai/codex"),
    ("pi", "@earendil-works/pi-coding-agent"),
    ("gemini", "@google/gemini-cli"),
    ("opencode", "opencode-ai"),
    ("qwen", "@qwen-code/qwen-code"),
    ("amp", "@sourcegraph/amp"),
];

pub fn npm_package(label: &str) -> Option<&'static str> {
    INSTALLS.iter().find(|(l, _)| *l == label).map(|(_, package)| *package)
}

pub fn commands(label: &str) -> &'static [&'static str] {
    AGENTS.iter().find(|a| a.label == label).map(|a| a.names).unwrap_or(&[])
}

fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).find(|part| !part.is_empty()).unwrap_or(path)
}

fn plain(name: &str) -> String {
    let mut name = name.trim().trim_matches(['"', '\'']).to_lowercase();
    for suffix in [".exe", ".cmd", ".bat", ".ps1", ".mjs", ".cjs", ".js"] {
        if name.ends_with(suffix) {
            name.truncate(name.len() - suffix.len());
            break;
        }
    }
    name
}

fn by_name(name: &str) -> Option<&'static str> {
    let name = plain(basename(name));
    if name.strip_prefix("muse-bin-").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())) {
        return Some("muse");
    }
    AGENTS.iter().find(|a| a.names.contains(&name.as_str())).map(|a| a.label)
}

fn by_package(path: &str) -> Option<&'static str> {
    let parts: Vec<String> = path.split(['/', '\\']).filter(|part| !part.is_empty()).map(str::to_lowercase).collect();
    let after = parts.iter().rposition(|part| part == "node_modules")? + 1;
    PACKAGES.iter().find(|(package, _)| parts[after..].starts_with(&package.iter().map(|p| p.to_string()).collect::<Vec<_>>())).map(|(_, label)| *label)
}

fn is_runtime(name: &str) -> bool {
    matches!(name, "node" | "bun" | "deno") || name.strip_prefix("python").is_some_and(|v| v.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

pub fn identify(process: &str, args: &[String]) -> Option<&'static str> {
    let process = plain(basename(process));
    if let Some(label) = by_name(&process) {
        return Some(label);
    }
    if !is_runtime(&process) {
        return None;
    }
    for arg in args {
        if matches!(arg.as_str(), "-e" | "-c" | "-p" | "-m" | "--eval" | "--print") {
            return None;
        }
        if arg.starts_with('-') {
            continue;
        }
        return by_name(arg).or_else(|| by_package(arg));
    }
    None
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum RuleState {
    Idle,
    Working,
    Blocked,
    Unknown,
}

#[derive(Deserialize, Default)]
struct RawGate {
    #[serde(default)]
    all: Vec<RawGate>,
    #[serde(default)]
    any: Vec<RawGate>,
    #[serde(default)]
    not: Vec<RawGate>,
    #[serde(default)]
    contains: Vec<String>,
    #[serde(default)]
    regex: Vec<String>,
    #[serde(default)]
    line_regex: Vec<String>,
}

#[derive(Deserialize)]
struct RawRule {
    #[serde(default)]
    id: String,
    state: Option<RuleState>,
    #[serde(default)]
    priority: i32,
    #[serde(default = "whole_recent")]
    region: String,
    #[serde(default)]
    skip_state_update: bool,
    #[serde(flatten)]
    gate: RawGate,
}

fn whole_recent() -> String {
    "whole_recent".to_string()
}

#[derive(Deserialize)]
struct RawManifest {
    #[serde(default)]
    rules: Vec<RawRule>,
}

struct Gate {
    all: Vec<Gate>,
    any: Vec<Gate>,
    not: Vec<Gate>,
    contains: Vec<String>,
    regex: Vec<Regex>,
    line_regex: Vec<Regex>,
}

struct Rule {
    id: String,
    result: Option<Detected>,
    priority: i32,
    region: String,
    gate: Gate,
}

fn compile(gate: RawGate) -> Result<Gate, String> {
    let many = |gates: Vec<RawGate>| gates.into_iter().map(compile).collect::<Result<Vec<_>, _>>();
    let patterns = |list: Vec<String>| list.iter().map(|p| Regex::new(p).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>();
    Ok(Gate {
        all: many(gate.all)?,
        any: many(gate.any)?,
        not: many(gate.not)?,
        contains: gate.contains.iter().map(|needle| needle.to_lowercase()).collect(),
        regex: patterns(gate.regex)?,
        line_regex: patterns(gate.line_regex)?,
    })
}

fn load(text: &str) -> Result<Vec<Rule>, String> {
    let raw: RawManifest = toml::from_str(text).map_err(|e| e.to_string())?;
    raw.rules
        .into_iter()
        .map(|rule| {
            let result = match rule.state {
                Some(RuleState::Idle) => Some(Detected::Idle),
                Some(RuleState::Working) => Some(Detected::Working),
                Some(RuleState::Blocked) => Some(Detected::Blocked),
                Some(RuleState::Unknown) | None => None,
            };
            Ok(Rule { id: rule.id, result: result.filter(|_| !rule.skip_state_update), priority: rule.priority, region: rule.region, gate: compile(rule.gate)? })
        })
        .collect()
}

struct Loaded {
    rules: Vec<Rule>,
    local: bool,
}

static OVERRIDES: OnceLock<HashMap<String, String>> = OnceLock::new();

pub fn use_overrides(texts: HashMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    let good = texts
        .into_iter()
        .filter(|(label, text)| match (name(label), load(text)) {
            (None, _) => {
                problems.push(format!("{label}: not an agent Nmux knows"));
                false
            }
            (_, Err(why)) => {
                problems.push(format!("{label}: {why}"));
                false
            }
            _ => true,
        })
        .collect();
    let _ = OVERRIDES.set(good);
    problems
}

fn loaded(label: &str) -> Option<&'static Loaded> {
    static LOADED: OnceLock<HashMap<&'static str, Loaded>> = OnceLock::new();
    LOADED
        .get_or_init(|| {
            let local = OVERRIDES.get();
            AGENTS
                .iter()
                .filter_map(|a| {
                    let own = local.and_then(|texts| texts.get(a.label)).and_then(|text| load(text).ok());
                    let local = own.is_some();
                    own.or_else(|| load(a.manifest).ok()).map(|rules| (a.label, Loaded { rules, local }))
                })
                .collect()
        })
        .get(label)
}

fn rules(label: &str) -> Option<&'static [Rule]> {
    loaded(label).map(|l| l.rules.as_slice())
}

pub fn explain(label: &str, signals: Signals) -> String {
    let Some(loaded) = loaded(label) else {
        return format!("{label}: Nmux has no rules for this agent");
    };
    let mut hits: Vec<&Rule> = loaded
        .rules
        .iter()
        .filter(|rule| {
            let text = region(signals, &rule.region);
            matches(&rule.gate, text, &text.to_lowercase())
        })
        .collect();
    hits.sort_by_key(|rule| std::cmp::Reverse(rule.priority));
    let word = |result: Option<Detected>| match result {
        Some(Detected::Blocked) => "blocked",
        Some(Detected::Working) => "working",
        Some(Detected::Idle) => "idle",
        None => "no change",
    };
    let mut out = format!("agent: {label} ({})\nrules: {}\n", name(label).unwrap_or(label), if loaded.local { "your own file" } else { "built in" });
    out += &format!("title: {:?}\nprogress: {:?}\n", signals.title, signals.progress);
    match hits.first() {
        Some(rule) => out += &format!("state: {} (rule {}, priority {}, looks at {})\n", word(rule.result), rule.id, rule.priority, rule.region),
        None => out += "state: idle (no rule matches, and a known agent with no match is idle)\n",
    }
    for rule in hits.iter().skip(1) {
        out += &format!("also matches: {} -> {} (priority {}, looks at {})\n", rule.id, word(rule.result), rule.priority, rule.region);
    }
    out
}

fn matches(gate: &Gate, text: &str, lower: &str) -> bool {
    gate.contains.iter().all(|needle| lower.contains(needle))
        && gate.regex.iter().all(|regex| regex.is_match(text))
        && gate.line_regex.iter().all(|regex| text.lines().any(|line| regex.is_match(line)))
        && gate.all.iter().all(|nested| matches(nested, text, lower))
        && (gate.any.is_empty() || gate.any.iter().any(|nested| matches(nested, text, lower)))
        && !gate.not.iter().any(|nested| matches(nested, text, lower))
}

#[derive(Clone, Copy, Default)]
pub struct Signals<'a> {
    pub screen: &'a str,
    pub title: &'a str,
    pub progress: &'a str,
}

pub fn classify(label: &str, signals: Signals) -> Option<Detected> {
    let rules = rules(label)?;
    let mut best: Option<&Rule> = None;
    for rule in rules {
        let text = region(signals, &rule.region);
        if matches(&rule.gate, text, &text.to_lowercase()) && best.is_none_or(|b| b.priority < rule.priority) {
            best = Some(rule);
        }
    }
    match best {
        Some(rule) => rule.result,
        None => Some(Detected::Idle),
    }
}

fn region<'a>(signals: Signals<'a>, spec: &str) -> &'a str {
    let content = signals.screen;
    let lines: Vec<&str> = content.lines().collect();
    match spec.trim() {
        "osc_title" => signals.title,
        "osc_progress" => signals.progress,
        "whole_recent" => content,
        "after_last_prompt_marker" => match lines.iter().rposition(|line| is_prompt(line)) {
            Some(index) => from_line(content, &lines, index + 1),
            None => content,
        },
        "before_current_prompt_marker" => match current_prompt(&lines) {
            Some(index) => &content[..line_start(content, &lines, index)],
            None => content,
        },
        "whole_recent_without_current_prompt_marker" => match current_prompt(&lines) {
            Some(_) => "",
            None => content,
        },
        "current_prompt_block_marker" => {
            current_prompt(&lines).and_then(|prompt| lines[..prompt].iter().rev().find(|line| is_block(line)).copied()).unwrap_or("")
        }
        "after_current_prompt_block_marker" => current_prompt(&lines)
            .and_then(|prompt| lines[..prompt].iter().rposition(|line| is_block(line)))
            .map(|index| from_line(content, &lines, index))
            .unwrap_or(""),
        "prompt_box_body" => match box_top(&lines) {
            Some(top) => {
                let end = lines[top + 1..].iter().position(|line| is_rule(line)).map_or(lines.len(), |i| top + 1 + i);
                &content[line_start(content, &lines, top + 1)..line_start(content, &lines, end)]
            }
            None => "",
        },
        "above_prompt_box" => above_box(content, &lines),
        "last_non_empty_above_prompt_box" => above_box(content, &lines).lines().rev().find(|line| !line.trim().is_empty()).unwrap_or(""),
        "after_last_horizontal_rule" => match lines.iter().rposition(|line| is_rule(line)) {
            Some(index) => from_line(content, &lines, index + 1),
            None => content,
        },
        spec => {
            let non_empty = || lines.iter().enumerate().filter(|(_, line)| !line.trim().is_empty());
            if let Some(count) = counted(spec, "bottom_lines") {
                from_line(content, &lines, lines.len().saturating_sub(count))
            } else if let Some(count) = counted(spec, "bottom_non_empty_lines") {
                non_empty().rev().take(count).last().map_or("", |(index, _)| from_line(content, &lines, index))
            } else if let Some(count) = counted(spec, "top_non_empty_lines") {
                non_empty().take(count).last().map_or("", |(index, _)| &content[..line_start(content, &lines, index + 1)])
            } else {
                ""
            }
        }
    }
}

fn counted(spec: &str, name: &str) -> Option<usize> {
    spec.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')?.parse().ok()
}

fn line_start(content: &str, lines: &[&str], index: usize) -> usize {
    match lines.get(index) {
        Some(line) => line.as_ptr() as usize - content.as_ptr() as usize,
        None => content.len(),
    }
}

fn from_line<'a>(content: &'a str, lines: &[&str], index: usize) -> &'a str {
    &content[line_start(content, lines, index)..]
}

fn is_prompt(line: &str) -> bool {
    line == "›" || line.starts_with("› ")
}

fn is_block(line: &str) -> bool {
    line.starts_with(['•', '■', '✗', '✓'])
}

fn current_prompt(lines: &[&str]) -> Option<usize> {
    let prompt = lines.iter().rposition(|line| is_prompt(line))?;
    (!lines[prompt + 1..].iter().any(|line| is_block(line))).then_some(prompt)
}

fn is_rule(line: &str) -> bool {
    let line = line.trim();
    let dashes = line.chars().take_while(|c| *c == '─').count();
    dashes > 0 && (dashes >= 3 || line.chars().count() == dashes)
}

fn box_top(lines: &[&str]) -> Option<usize> {
    (0..lines.len()).rev().filter(|index| is_rule(lines[*index])).nth(1)
}

fn above_box<'a>(content: &'a str, lines: &[&str]) -> &'a str {
    match box_top(lines) {
        Some(top) => &content[..line_start(content, lines, top)],
        None => content,
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Report {
    pub state: Detected,
    pub app: String,
}

pub fn parse_report(body: &str) -> Option<Option<Report>> {
    let mut state = None;
    let mut app = String::new();
    for field in body.split(':') {
        match field.split_once('=')? {
            ("state", value) => state = Some(value),
            ("id", value) if !value.is_empty() => return None,
            ("app", value) => app = value.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).take(32).collect::<String>().to_lowercase(),
            _ => {}
        }
    }
    let state = match state? {
        "clear" => return Some(None),
        "working" => Detected::Working,
        "blocked" | "error" => Detected::Blocked,
        "idle" | "done" => Detected::Idle,
        _ => return None,
    };
    Some(Some(Report { state, app }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn every_bundled_manifest_loads() {
        for agent in AGENTS {
            let rules = load(agent.manifest).unwrap_or_else(|e| panic!("{}: {e}", agent.label));
            assert!(!rules.is_empty(), "{}", agent.label);
            assert_eq!(name(agent.label), Some(agent.name));
        }
    }

    #[test]
    fn agents_are_recognised_by_process_or_script() {
        assert_eq!(identify("codex.exe", &[]), Some("codex"));
        assert_eq!(identify("C:\\bin\\OpenCode.exe", &[]), Some("opencode"));
        assert_eq!(identify("kiro-cli", &[]), Some("kiro"));
        assert_eq!(identify("muse-bin-0.1.0-R708.1", &[]), Some("muse"));
        assert_eq!(identify("node.exe", &args(&["C:\\npm\\node_modules\\@openai\\codex\\bin\\codex.js", "resume"])), Some("codex"));
        assert_eq!(identify("node", &args(&["--no-warnings", "/usr/lib/node_modules/@google/gemini-cli/dist/index.js"])), Some("gemini"));
        assert_eq!(identify("node", &args(&["/x/node_modules/@github/copilot/index.js"])), Some("copilot"));
        assert_eq!(identify("python3.12", &args(&["/home/me/.local/bin/hermes"])), Some("hermes"));
    }

    #[test]
    fn other_programs_are_not_agents() {
        assert_eq!(identify("bash", &args(&["codex"])), None);
        assert_eq!(identify("node", &args(&["-e", "codex"])), None);
        assert_eq!(identify("python", &args(&["-c", "print('gemini')"])), None);
        assert_eq!(identify("node", &args(&["server.js", "codex"])), None);
        assert_eq!(identify("Cursor.exe", &[]), None, "the editor is not the agent");
        assert_eq!(identify("claude.exe", &[]), None, "claude has its own detection");
        assert_eq!(identify("muse-binary", &[]), None);
    }

    #[test]
    fn codex_states_follow_its_title_and_screen() {
        let on = |title, screen| classify("codex", Signals { screen, title, progress: "" });
        assert_eq!(on("⠋ fix the bug", ""), Some(Detected::Working));
        assert_eq!(on("Action Required", ""), Some(Detected::Blocked));
        assert_eq!(on("my-project", "› \n"), Some(Detected::Idle));
        assert_eq!(on("", "• Ran tests\n\nAllow command?\n  1. Yes\n  2. No\n"), Some(Detected::Blocked));
        assert_eq!(on("", "• Working (12s • esc to interrupt)\n\n› \n"), Some(Detected::Working));
        assert_eq!(on("", "nothing known"), Some(Detected::Idle), "a known agent with no match is idle");
        assert_eq!(classify("nobody", Signals::default()), None);
    }

    #[test]
    fn explain_names_the_rule_that_decided() {
        let text = explain("codex", Signals { screen: "", title: "Action Required", progress: "" });
        assert!(text.contains("state: blocked (rule osc_title_blocked, priority 1100, looks at osc_title)"), "{text}");
        assert!(text.contains("rules: built in"), "{text}");
        assert!(explain("codex", Signals::default()).contains("no rule matches"));
        assert!(explain("nobody", Signals::default()).contains("no rules"));
    }

    #[test]
    fn progress_reports_are_a_region() {
        let on = |progress| classify("grok", Signals { screen: "", title: "", progress });
        assert_eq!(on("4;1;-1"), Some(Detected::Working));
        assert_eq!(on("4;0;0"), Some(Detected::Idle));
    }

    #[test]
    fn regions_cut_the_screen() {
        let screen = "one\n\ntwo\n────\nbody\n────\nfoot\n";
        let cut = |spec| region(Signals { screen, title: "t", progress: "p" }, spec);
        assert_eq!(cut("osc_title"), "t");
        assert_eq!(cut("osc_progress"), "p");
        assert_eq!(cut("bottom_non_empty_lines(2)"), "────\nfoot\n");
        assert_eq!(cut("bottom_lines(1)"), "foot\n");
        assert_eq!(cut("top_non_empty_lines(2)"), "one\n\ntwo\n");
        assert_eq!(cut("prompt_box_body"), "body\n");
        assert_eq!(cut("above_prompt_box"), "one\n\ntwo\n");
        assert_eq!(cut("last_non_empty_above_prompt_box"), "two");
        assert_eq!(cut("after_last_horizontal_rule"), "foot\n");
        assert_eq!(cut("made_up"), "");
        let codex = "• did it\n› old\n• answer\n› now\ntail";
        let cut = |spec| region(Signals { screen: codex, ..Signals::default() }, spec);
        assert_eq!(cut("after_last_prompt_marker"), "tail");
        assert_eq!(cut("before_current_prompt_marker"), "• did it\n› old\n• answer\n");
        assert_eq!(cut("whole_recent_without_current_prompt_marker"), "");
        assert_eq!(cut("current_prompt_block_marker"), "• answer");
    }

    #[test]
    fn status_reports_are_read() {
        let report = |state, app: &str| Some(Some(Report { state, app: app.to_string() }));
        assert_eq!(parse_report("state=blocked:app=my-agent"), report(Detected::Blocked, "my-agent"));
        assert_eq!(parse_report("state=working:progress=40:title=Zm9v"), report(Detected::Working, ""));
        assert_eq!(parse_report("state=done:app=My Agent!"), report(Detected::Idle, "myagent"));
        assert_eq!(parse_report("state=error"), report(Detected::Blocked, ""));
        assert_eq!(parse_report("state=clear"), Some(None));
        assert_eq!(parse_report("state=working:id=helper"), None, "a child record is not the pane's state");
        assert_eq!(parse_report("state=dancing"), None);
        assert_eq!(parse_report("nonsense"), None);
    }
}
