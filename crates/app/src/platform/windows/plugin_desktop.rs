//! Windows catalog and execution for targets already authorized by the host.

use crate::shell::ShellError;
use arke_plugin_api::popup::{Application, Target};
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT,
    SHGetKnownFolderItem, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};

fn item_name(item: &IShellItem, kind: windows::Win32::UI::Shell::SIGDN) -> Option<String> {
    use windows::Win32::System::Com::CoTaskMemFree;
    // SAFETY: the shell returns a COM-allocated, NUL-terminated name.
    let name = unsafe { item.GetDisplayName(kind) }.ok()?;
    // SAFETY: the shell name stays valid until freed below.
    let text = unsafe { name.to_string() }.ok();
    // SAFETY: the returned buffer belongs to the caller.
    unsafe { CoTaskMemFree(Some(name.0.cast())) };
    text
}
fn apps() -> Result<Vec<Application>, ShellError> {
    let _com = arke_platform::windows::fileops::Com::init()?;
    // SAFETY: COM is initialized on this thread and the folder ID is a Windows constant.
    let folder: IShellItem =
        unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) }?;
    // SAFETY: the live Shell item is used on its COM thread.
    let items = unsafe { folder.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) }?;
    let mut result = Vec::new();
    let mut seen = std::collections::HashSet::new();
    loop {
        let mut slot = [None];
        let mut count = 0;
        // SAFETY: the buffer and count out-parameter remain writable for the call.
        unsafe { items.Next(&mut slot, Some(&raw mut count)) }?;
        if count == 0 {
            break;
        }
        if let Some(item) = slot[0].take()
            && let Some(label) = item_name(&item, SIGDN_NORMALDISPLAY)
            && let Some(id) = item_name(&item, SIGDN_PARENTRELATIVEPARSING)
            && seen.insert(id.to_lowercase())
        {
            result.push(Application {
                label,
                id,
                path: None,
            });
        }
    }
    result.sort_by(|a, b| a.label.cmp(&b.label));
    Ok(result)
}

pub(crate) fn scan() -> Vec<Application> {
    let mut rows = apps().unwrap_or_else(|e| {
        log::warn!("AppsFolder: {e}");
        Vec::new()
    });
    let mut paths = std::collections::HashMap::new();

    add_start_menu_shortcuts(&mut rows, &mut paths);
    add_app_paths(&mut rows, &mut paths);
    rows.sort_by_key(|a| a.label.to_lowercase());
    let mut locations = std::collections::HashMap::new();
    let mut by_path: Vec<_> = paths.into_iter().collect();
    by_path.sort_by_key(|(path, _)| {
        let is_exe = Path::new(path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
        (!is_exe, path.clone())
    });
    for (path, id) in by_path {
        locations.entry(id).or_insert_with(|| PathBuf::from(path));
    }
    for row in &mut rows {
        let path = Path::new(&row.id);
        row.path = if path.is_absolute()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
        {
            crate::platform::windows::read_shortcut(path)
                .filter(|(_, directory)| !directory)
                .map(|(target, _)| target)
        } else {
            locations
                .remove(&row.id)
                .or_else(|| path.is_absolute().then(|| path.to_owned()))
        };
    }
    rows.truncate(2048);
    rows
}

fn parse_exe_candidate(raw: &str) -> Option<PathBuf> {
    let expanded = crate::shell::Shell::expand_env(&crate::platform::SystemShell, raw.trim());
    let trimmed = expanded.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next()?
    } else if let Some(idx) = trimmed.to_ascii_lowercase().find(".exe") {
        &trimmed[..idx + 4]
    } else {
        trimmed.split(',').next()?.trim()
    };
    let path = PathBuf::from(candidate.trim());
    (path.is_absolute()
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        && path.is_file())
    .then_some(path)
}

fn matches_app_stem(row: &Application, stem: &str) -> bool {
    if row.label.eq_ignore_ascii_case(stem) {
        return true;
    }
    let id = &row.id;
    id.eq_ignore_ascii_case(stem)
        || Path::new(id)
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case(stem))
        || id
            .split(|c: char| !c.is_alphanumeric())
            .any(|part| !part.is_empty() && part.eq_ignore_ascii_case(stem))
}

fn add_app_paths(
    rows: &mut Vec<Application>,
    paths: &mut std::collections::HashMap<String, String>,
) {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    const KEYS: [&str; 2] = [
        r"Software\Microsoft\Windows\CurrentVersion\App Paths",
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths",
    ];

    for key in KEYS {
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            for exe in arke_platform::windows::reg_subkeys(hive, key) {
                let Some(value) =
                    arke_platform::windows::read_reg_string(hive, &format!(r"{key}\{exe}"), "")
                else {
                    continue;
                };
                let Some(path) = parse_exe_candidate(&value) else {
                    continue;
                };
                let Some(stem) = Path::new(&exe).file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let path_key = arke_core::path::key(&path);
                if paths.contains_key(&path_key) {
                    continue;
                }
                let existing = rows.iter().find(|r| matches_app_stem(r, stem));
                let id = if let Some(Application { id, .. }) = existing {
                    id.clone()
                } else {
                    let id = path.to_string_lossy().into_owned();
                    rows.push(Application {
                        label: stem.to_string(),
                        id: id.clone(),
                        path: None,
                    });
                    id
                };
                paths.insert(path_key, id);
            }
        }
    }
}

fn add_start_menu_shortcuts(
    rows: &mut Vec<Application>,
    paths: &mut std::collections::HashMap<String, String>,
) {
    // Start-menu shortcuts cover installations with no App Paths registration. Reuse an
    // AppsFolder result when the shortcut has the same display name.
    let uninstall_name = rust_i18n::t!("plugins.uninstall", locale = "zh-CN");
    let mut folders = Vec::new();
    let mut visited = std::collections::HashSet::new();
    for var in ["APPDATA", "PROGRAMDATA"] {
        if let Some(base) = std::env::var_os(var) {
            folders.push(PathBuf::from(base).join(r"Microsoft\Windows\Start Menu"));
        }
    }
    while let Some(folder) = folders.pop() {
        if !visited.insert(arke_core::path::key(&folder)) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            use std::os::windows::fs::MetadataExt as _;
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let path = entry.path();
            if meta.is_dir() {
                if meta.file_attributes() & 0x400 == 0 {
                    folders.push(path);
                }
                continue;
            }
            if !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
            {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|n| n.to_str()) else {
                continue;
            };
            let lower_name = name.to_lowercase();
            if lower_name.starts_with("uninstall ")
                || lower_name.starts_with(uninstall_name.as_ref())
            {
                continue;
            }
            let shortcut = crate::platform::windows::read_shortcut(&path);
            let id = if let Some(Application { id, .. }) =
                rows.iter().find(|r| r.label.eq_ignore_ascii_case(name))
            {
                let id = id.clone();
                if let Some((target, false)) = shortcut
                    && target
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
                {
                    paths
                        .entry(arke_core::path::key(&target))
                        .or_insert_with(|| id.clone());
                }
                id
            } else if let Some((target, false)) = shortcut {
                if !target
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
                {
                    continue;
                }
                let exe_name = target
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if exe_name.starts_with("unins") {
                    continue;
                }
                let target_key = arke_core::path::key(&target);
                if let Some(id) = paths.get(&target_key) {
                    id.clone()
                } else {
                    let id = path.to_string_lossy().into_owned();
                    rows.push(Application {
                        label: name.to_string(),
                        id: id.clone(),
                        path: None,
                    });
                    paths.insert(target_key, id.clone());
                    id
                }
            } else {
                continue;
            };
            paths.insert(arke_core::path::key(&path), id);
        }
    }
}

/// Ask Windows to elevate the selected Shell item, keeping shortcut arguments intact.
pub(crate) fn run_as_admin(id: &str) -> Result<(), String> {
    use windows::Win32::{
        Foundation::ERROR_CANCELLED,
        System::Com::CoTaskMemFree,
        UI::Shell::{
            SEE_MASK_INVOKEIDLIST, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, SHParseDisplayName,
            ShellExecuteExW,
        },
    };
    let _com = arke_platform::windows::fileops::Com::init().map_err(|e| e.to_string())?;
    let name = if Path::new(id).is_absolute() {
        windows::core::HSTRING::from(id)
    } else {
        windows::core::HSTRING::from(format!(r"shell:AppsFolder\{id}"))
    };
    let mut item = std::ptr::null_mut();
    // SAFETY: the UTF-16 name and output pointer are valid through the call.
    unsafe { SHParseDisplayName(&name, None, &raw mut item, 0, None) }
        .map_err(|e| e.to_string())?;
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        lpIDList: item.cast(),
        lpVerb: windows::core::w!("runas"),
        fMask: SEE_MASK_INVOKEIDLIST | SEE_MASK_NOASYNC,
        nShow: 1,
        ..Default::default()
    };
    // SAFETY: info and the Shell item outlive this synchronous call.
    let result = unsafe { ShellExecuteExW(&raw mut info) };
    // SAFETY: the caller owns the PIDL allocated by SHParseDisplayName.
    unsafe { CoTaskMemFree(Some(item.cast())) };
    match result {
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => Ok(()),
        result => result.map_err(|e| e.to_string()),
    }
}

/// SetSuspendState is not a rundll32 entry point. Enable shutdown privilege
/// on this dedicated worker's token, without changing other Arke threads.
fn sleep_computer() -> windows::core::Result<()> {
    use windows::Win32::{
        Foundation::{CloseHandle, GetLastError, HANDLE, LUID},
        Security::{
            AdjustTokenPrivileges, ImpersonateSelf, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW,
            RevertToSelf, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME, SecurityImpersonation,
            TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
        },
        System::{
            Power::SetSuspendState,
            Threading::{GetCurrentThread, OpenThreadToken},
        },
    };
    let mut luid = LUID::default();
    // SAFETY: the privilege name is a Windows constant and luid is writable.
    unsafe { LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &raw mut luid) }?;
    // SAFETY: the worker owns this impersonation scope and reverts below.
    unsafe { ImpersonateSelf(SecurityImpersonation) }?;
    let result = (|| {
        let mut token = HANDLE::default();
        // SAFETY: this returns the current worker's pseudo-handle.
        let thread = unsafe { GetCurrentThread() };
        // SAFETY: token is a writable output pointer.
        unsafe { OpenThreadToken(thread, TOKEN_ADJUST_PRIVILEGES, true, &raw mut token) }?;
        let state = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        // SAFETY: the token is live and state contains its advertised single privilege.
        let adjusted = unsafe {
                AdjustTokenPrivileges(token, false, Some(&raw const state), 0, None, None)
            }
            // SAFETY: read the thread's status immediately after AdjustTokenPrivileges.
            .and_then(|()| unsafe { GetLastError() }.ok());
        // SAFETY: this closes the handle owned by this scope exactly once.
        let _ = unsafe { CloseHandle(token) };
        adjusted?;
        // SAFETY: called on the dedicated worker only after the user confirms Sleep.
        if unsafe { SetSuspendState(false, false, false) } {
            Ok(())
        } else {
            Err(windows::core::Error::from_thread())
        }
    })();
    // SAFETY: this restores the worker's original identity before returning.
    unsafe { RevertToSelf() }?;
    result
}

pub(crate) fn execute(target: Target, shell: &dyn crate::shell::Shell) -> Result<(), String> {
    let windows =
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    let sys = windows.join("System32");
    let exe = |program: &Path, args: &[&str]| {
        Command::new(program)
            .args(args)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    match &target {
        Target::File(path) => shell.open(path, None).map_err(|e| e.to_string()),
        Target::System(key) if key == "recycle" => {
            exe(&windows.join("explorer.exe"), &["shell:RecycleBinFolder"])
        }
        Target::App(id) if Path::new(id).is_absolute() => {
            shell.open(Path::new(id), None).map_err(|e| e.to_string())
        }
        Target::App(id) => exe(
            &windows.join("explorer.exe"),
            &[&format!(r"shell:AppsFolder\{id}")],
        ),
        Target::System(key) if key == "lock" => {
            // SAFETY: requests the interactive user's explicitly confirmed action.
            unsafe { windows::Win32::System::Shutdown::LockWorkStation() }
                .map_err(|e| e.to_string())
        }
        Target::System(key) if key == "sleep" => sleep_computer().map_err(|e| e.to_string()),
        Target::System(key) if key == "hibernate" => exe(&sys.join("shutdown.exe"), &["/h"]),
        Target::System(key) if key == "signout" => exe(&sys.join("shutdown.exe"), &["/l"]),
        Target::System(key) if key == "shutdown" => {
            exe(&sys.join("shutdown.exe"), &["/s", "/t", "0"])
        }
        Target::System(key) if key == "restart" => {
            exe(&sys.join("shutdown.exe"), &["/r", "/t", "0"])
        }
        Target::System(key) if key == "taskmgr" => exe(&sys.join("Taskmgr.exe"), &[]),
        Target::System(key) if key == "control" => exe(&sys.join("control.exe"), &[]),
        Target::System(key) if key == "cmd" => exe(&sys.join("cmd.exe"), &[]),
        Target::System(key) if key == "powershell" => {
            exe(&sys.join("WindowsPowerShell\\v1.0\\powershell.exe"), &[])
        }
        Target::System(key) if key == "devmgmt" => shell
            .open(&sys.join("devmgmt.msc"), None)
            .map_err(|e| e.to_string()),
        Target::System(key) if key == "services" => shell
            .open(&sys.join("services.msc"), None)
            .map_err(|e| e.to_string()),
        Target::System(key) if key == "regedit" => shell
            .open(&windows.join("regedit.exe"), None)
            .map_err(|e| e.to_string()),
        Target::System(key) => {
            let uri = match key.as_str() {
                "settings" => "ms-settings:",
                "appsfeatures" => "ms-settings:appsfeatures",
                "network" => "ms-settings:network",
                "sound" => "ms-settings:sound",
                "display" => "ms-settings:display",
                "bluetooth" => "ms-settings:bluetooth",
                "update" => "ms-settings:windowsupdate",
                "personalization" => "ms-settings:personalization",
                "privacy" => "ms-settings:privacy",
                "storage" => "ms-settings:storagesense",
                "time" => "ms-settings:dateandtime",
                "power" => "ms-settings:powersleep",
                _ => return Err(format!("Unknown system command {key}")),
            };
            exe(&windows.join("explorer.exe"), &[uri])
        }
        Target::Callback => Ok(()),
    }
}
