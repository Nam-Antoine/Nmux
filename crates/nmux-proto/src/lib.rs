use nmux_core::{Closed, Created, Dir, MachineId, PaneId, PaneSpec, Settings, Side, State, TabId, WorkspaceId};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const PROTOCOL_VERSION: u32 = 1;

pub const MAX_FRAME: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub id: u64,
    #[serde(flatten)]
    pub op: Op,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Op {
    #[serde(rename_all = "camelCase")]
    Hello { token: String, protocol: u32 },
    GetState,

    #[serde(rename_all = "camelCase")]
    CreateWorkspace {
        name: Option<String>,
        cwd: String,
        pane: PaneSpec,
        #[serde(default)]
        machine: Option<MachineId>,
    },

    #[serde(rename_all = "camelCase")]
    AddMachine { label: Option<String>, target: String },
    RenameMachine { machine: MachineId, label: String },
    TrustMachine { machine: MachineId, trusted: bool },
    SetSettings { settings: Settings },
    RemoveMachine { machine: MachineId },
    CheckMachine { machine: MachineId },
    ListSshHosts,
    #[serde(rename_all = "camelCase")]
    CreateTab { workspace: WorkspaceId, name: Option<String>, pane: PaneSpec },
    #[serde(rename_all = "camelCase")]
    SplitPane { target: PaneId, dir: Dir, pane: PaneSpec },

    ClosePane { pane: PaneId },
    StopPane { pane: PaneId },
    CloseTab { tab: TabId },
    CloseWorkspace { workspace: WorkspaceId },

    FocusPane { pane: PaneId },
    SelectTab { tab: TabId },
    SelectWorkspace { workspace: WorkspaceId },
    FocusSide { pane: PaneId, side: Side },
    SwapPanes { a: PaneId, b: PaneId },
    MovePane { pane: PaneId, target: PaneId, side: Side },
    BreakPane { pane: PaneId },
    SetRatio { tab: TabId, path: Vec<u8>, ratio: f32 },
    ResizeSplit { pane: PaneId, side: Side, delta: f32 },
    ToggleZoom { pane: PaneId },

    RenamePane { pane: PaneId, name: String },
    RenameTab { tab: TabId, name: Option<String> },
    RenameWorkspace { workspace: WorkspaceId, name: String },

    RestartPane { pane: PaneId },
    TeleportPane { pane: PaneId },

    Attach { pane: PaneId },
    Write { pane: PaneId, data: String },
    SendText { pane: PaneId, text: String },
    Resize { pane: PaneId, cols: u16, rows: u16 },

    ListDir {
        path: String,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    ReadFile {
        path: String,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    MakeDir {
        path: String,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    MakeFile {
        path: String,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    RenamePath {
        from: String,
        to: String,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    RemovePath {
        path: String,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    RestorePath {
        path: String,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    DiscardDownload {
        path: String,
    },
    UploadPaths {
        sources: Vec<String>,
        to: String,
        overwrite: bool,
        #[serde(default)]
        machine: Option<MachineId>,
    },
    DownloadPath { path: String, machine: MachineId },
    CheckPath { path: String },
    PasteImage { pane: PaneId, extension: String, data: String },

    ListPorts,
    ListMachinePorts { machine: MachineId },
    GitChanges { workspace: WorkspaceId },
    GitDiff { workspace: WorkspaceId, path: String, untracked: bool },
    Explain { pane: PaneId },
    ListAgents,
    GitWorktrees { workspace: WorkspaceId },
    AddWorktree {
        workspace: WorkspaceId,
        branch: String,
        #[serde(default)]
        base: Option<String>,
    },
    RemoveWorktree { workspace: WorkspaceId, path: String, force: bool },
    ListForwards,
    #[serde(rename_all = "camelCase")]
    StartForward { host: String, remote_port: u16, local_port: Option<u16> },
    StopForward { forward: u32 },
    RemoveForward { forward: u32 },

    SetWindowVisible { visible: bool },
    Shutdown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ServerMessage {
    Reply {
        id: u64,
        #[serde(flatten)]
        result: ReplyResult,
    },
    Event(Event),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReplyResult {
    Ok(Reply),
    Err(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Reply {
    Done,
    #[serde(rename_all = "camelCase")]
    Hello { protocol: u32, server_version: String, pid: u32 },
    State { state: State },
    Created { created: Created },
    Closed { closed: Closed },
    Attached { snapshot: Snapshot },
    Flag { value: bool },
    Pane { pane: Option<PaneId> },
    Dir { path: String, entries: Vec<DirEntry> },
    File { file: FilePreview },
    Path { path: String },
    Ports { ports: Vec<ListeningPort> },
    Changes { changes: GitChanges },
    Diff { diff: String, truncated: bool },
    Worktrees { worktrees: Vec<Worktree> },
    Agents { agents: Vec<AgentChoice> },
    Text { text: String },
    Forwards { forwards: Vec<Forward> },
    SshHosts { hosts: Vec<SshHost> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentChoice {
    pub label: String,
    pub name: String,
    pub installed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SshHost {
    pub alias: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntry {
    pub name: String,
    pub dir: bool,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePreview {
    pub path: String,
    pub size: u64,
    pub content: FileContent,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FileContent {
    Text { text: String, truncated: bool },
    Image { mime: String, data: String },
    Binary,
    TooLarge,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedFile {
    pub path: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Worktree {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    pub main: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitChanges {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub files: Vec<ChangedFile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListeningPort {
    pub port: u16,
    pub address: String,
    pub pid: u32,
    pub process: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pane: Option<PaneId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ForwardState {
    Starting,
    Active,
    Stopped,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Forward {
    pub id: u32,
    pub host: String,
    pub remote_port: u16,
    pub local_port: u16,
    pub state: ForwardState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub data: String,
    pub seq: u64,
    pub cols: u16,
    pub rows: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum Event {
    State { state: State },
    Output { pane: PaneId, seq: u64, data: String },
    Attention {
        pane: PaneId,
        blocked: bool,
        #[serde(default)]
        seen: bool,
    },
    Forwards { forwards: Vec<Forward> },
}

pub async fn write_frame<W, T>(writer: &mut W, message: &T) -> std::io::Result<()>
where
    W: AsyncWrite + Unpin,
    T: Serialize,
{
    let body = serde_json::to_vec(message).map_err(std::io::Error::other)?;
    if body.len() > MAX_FRAME {
        return Err(std::io::Error::other("frame too large"));
    }
    writer.write_all(&(body.len() as u32).to_be_bytes()).await?;
    writer.write_all(&body).await?;
    writer.flush().await
}

pub async fn read_frame<R, T>(reader: &mut R) -> std::io::Result<Option<T>>
where
    R: AsyncRead + Unpin,
    T: for<'de> Deserialize<'de>,
{
    let mut len = [0u8; 4];
    match reader.read_exact(&mut len).await {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let len = u32::from_be_bytes(len) as usize;
    if len > MAX_FRAME {
        return Err(std::io::Error::other("frame too large"));
    }
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body).await?;
    serde_json::from_slice(&body).map(Some).map_err(std::io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nmux_core::PaneKind;

    #[test]
    fn requests_are_flat_json() {
        let req = Request { id: 7, op: Op::Resize { pane: PaneId(3), cols: 120, rows: 40 } };
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json, serde_json::json!({"id": 7, "op": "resize", "pane": 3, "cols": 120, "rows": 40}));
        assert_eq!(serde_json::from_value::<Request>(json).unwrap(), req);
    }

    #[test]
    fn a_request_about_a_forward_survives_the_wire() {
        for op in [Op::StopForward { forward: 4 }, Op::RemoveForward { forward: 4 }] {
            let req = Request { id: 7, op };
            let text = serde_json::to_string(&req).unwrap();
            assert_eq!(serde_json::from_str::<Request>(&text).unwrap(), req);
        }
    }

    #[test]
    fn file_ops_default_to_this_computer() {
        let op = |json: serde_json::Value| serde_json::from_value::<Op>(json).unwrap();
        assert_eq!(op(serde_json::json!({"op": "makeDir", "path": "/w/a"})), Op::MakeDir { path: "/w/a".into(), machine: None });
        assert_eq!(
            op(serde_json::json!({"op": "renamePath", "from": "/w/a", "to": "/w/b", "machine": 2})),
            Op::RenamePath { from: "/w/a".into(), to: "/w/b".into(), machine: Some(MachineId(2)) }
        );
        assert_eq!(
            op(serde_json::json!({"op": "uploadPaths", "sources": ["C:/a.txt"], "to": "~/w", "overwrite": false})),
            Op::UploadPaths { sources: vec!["C:/a.txt".into()], to: "~/w".into(), overwrite: false, machine: None }
        );
        assert!(serde_json::from_value::<Op>(serde_json::json!({"op": "downloadPath", "path": "/w/a"})).is_err());
        let reply = serde_json::to_value(Reply::Path { path: "C:/dl/a".into() }).unwrap();
        assert_eq!(reply, serde_json::json!({"kind": "path", "path": "C:/dl/a"}));
    }

    #[test]
    fn replies_and_events_round_trip() {
        let mut state = State::default();
        state.create_workspace(None, "/w".into(), PaneSpec::new(PaneKind::Claude), 1);
        let messages = [
            ServerMessage::Reply { id: 1, result: ReplyResult::Ok(Reply::Done) },
            ServerMessage::Reply { id: 2, result: ReplyResult::Err("no such pane".into()) },
            ServerMessage::Reply { id: 3, result: ReplyResult::Ok(Reply::Flag { value: true }) },
            ServerMessage::Event(Event::Output { pane: PaneId(1), seq: 9, data: "hi\r\n".into() }),
        ];
        for m in messages {
            let text = serde_json::to_string(&m).unwrap();
            assert_eq!(serde_json::from_str::<ServerMessage>(&text).unwrap(), m, "{text}");
        }
    }

    #[tokio::test]
    async fn frames_round_trip_and_oversize_is_refused() {
        let (mut a, mut b) = tokio::io::duplex(1024);
        let req = Request {
            id: 1,
            op: Op::CreateWorkspace { name: None, cwd: "C:\\x".into(), pane: PaneSpec::new(PaneKind::Shell), machine: None },
        };
        write_frame(&mut a, &req).await.unwrap();
        assert_eq!(read_frame::<_, Request>(&mut b).await.unwrap(), Some(req));

        a.write_all(&u32::MAX.to_be_bytes()).await.unwrap();
        assert!(read_frame::<_, Request>(&mut b).await.is_err());
        drop(a);
        let (a2, mut b2) = tokio::io::duplex(8);
        drop(a2);
        assert_eq!(read_frame::<_, Request>(&mut b2).await.unwrap(), None);
    }
}
