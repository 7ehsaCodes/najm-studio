//! Single-file distribution: the same executable installs, runs and uninstalls Studio.
//! Everything is per user (no administrator rights): `%LOCALAPPDATA%\Programs\NAJM Studio`,
//! Start menu and desktop shortcuts, and an entry in Windows' installed apps.

use serde::Serialize;
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

pub const PRODUCT: &str = "NAJM Studio";
const EXE: &str = "NAJM Studio.exe";
const OLD_EXE: &str = "NAJM Studio.old.exe";
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\NAJM Studio";
const WEBVIEW_DATA: &str = "ma.najm.studio";
pub const UNINSTALL_FLAG: &str = "--uninstall";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    App,
    Install,
    Uninstall,
}

/// Where Studio lives once installed, and where its shortcuts go.
#[derive(Clone, Debug)]
pub struct Layout {
    pub dir: PathBuf,
    pub start_menu: PathBuf,
    pub desktop: Option<PathBuf>,
    pub settings: Option<PathBuf>,
    pub registry: Option<&'static str>,
}

impl Layout {
    pub fn exe(&self) -> PathBuf {
        self.dir.join(EXE)
    }
    fn shortcuts(&self) -> Vec<PathBuf> {
        let name = format!("{PRODUCT}.lnk");
        let mut all = vec![self.start_menu.join(&name)];
        all.extend(self.desktop.as_ref().map(|desktop| desktop.join(&name)));
        all
    }
}

pub fn same_dir(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Decides what this launch is. Development builds always run the app.
pub fn mode(args: &[OsString], exe: &Path, layout: &Layout, release: bool) -> Mode {
    if args.iter().any(|arg| arg == UNINSTALL_FLAG) {
        return Mode::Uninstall;
    }
    let installed = exe.parent().is_some_and(|dir| same_dir(dir, &layout.dir));
    if !release || installed || args.iter().any(|arg| arg == "--app") {
        Mode::App
    } else {
        Mode::Install
    }
}

fn locked(error: io::Error) -> io::Error {
    io::Error::new(
        error.kind(),
        "NAJM Studio est peut-être ouvert. Ferme-le puis réessaie.",
    )
}

/// Copies `source` into the install folder. A running copy is renamed, not overwritten:
/// Windows lets a running program be renamed, and the old file is removed at next start.
pub fn install(source: &Path, layout: &Layout, desktop: bool, version: &str) -> io::Result<()> {
    fs::create_dir_all(&layout.dir)?;
    let target = layout.exe();
    let old = layout.dir.join(OLD_EXE);
    if target.exists() {
        let _ = fs::remove_file(&old);
        fs::rename(&target, &old).map_err(locked)?;
    }
    if let Err(error) = fs::copy(source, &target) {
        let _ = fs::rename(&old, &target);
        return Err(error);
    }
    let _ = fs::remove_file(&old);

    fs::create_dir_all(&layout.start_menu)?;
    shortcut(&target, &layout.start_menu.join(format!("{PRODUCT}.lnk")))?;
    if let Some(folder) = layout.desktop.as_ref().filter(|_| desktop) {
        fs::create_dir_all(folder)?;
        shortcut(&target, &folder.join(format!("{PRODUCT}.lnk")))?;
    }
    if let Some(key) = layout.registry {
        register(key, layout, &target, version)?;
    }
    Ok(())
}

/// Removes the program, its shortcuts and its Windows entry. Exported files are kept.
pub fn uninstall(layout: &Layout, keep_settings: bool) -> io::Result<()> {
    if layout.dir.exists() {
        fs::remove_dir_all(&layout.dir).map_err(locked)?;
    }
    for link in layout.shortcuts() {
        let _ = fs::remove_file(link);
    }
    if let Some(key) = layout.registry {
        let _ = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).delete_subkey_all(key);
    }
    if let Some(settings) = layout.settings.as_ref().filter(|_| !keep_settings) {
        let _ = fs::remove_dir_all(settings);
    }
    Ok(())
}

/// Removes the copy left by an update made while Studio was open.
pub fn tidy(layout: &Layout) {
    let _ = fs::remove_file(layout.dir.join(OLD_EXE));
}

pub fn installed_version(layout: &Layout) -> Option<String> {
    let key = layout.registry?;
    if !layout.exe().exists() {
        return None;
    }
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(key)
        .and_then(|entry| entry.get_value::<String, _>("DisplayVersion"))
        .ok()
}

fn register(key: &str, layout: &Layout, exe: &Path, version: &str) -> io::Result<()> {
    let (entry, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(key)?;
    let exe_text = exe.to_string_lossy();
    let size_kib = fs::metadata(exe).map(|meta| meta.len() / 1024).unwrap_or(0);
    entry.set_value("DisplayName", &PRODUCT)?;
    entry.set_value("DisplayVersion", &version)?;
    entry.set_value("Publisher", &"NAJM")?;
    entry.set_value("DisplayIcon", &format!("\"{exe_text}\",0"))?;
    entry.set_value("InstallLocation", &layout.dir.to_string_lossy().as_ref())?;
    entry.set_value(
        "UninstallString",
        &format!("\"{exe_text}\" {UNINSTALL_FLAG}"),
    )?;
    entry.set_value(
        "EstimatedSize",
        &u32::try_from(size_kib).unwrap_or(u32::MAX),
    )?;
    entry.set_value("NoModify", &1u32)?;
    entry.set_value("NoRepair", &1u32)?;
    Ok(())
}

/// Starts a program without a shell and without this process' WebView2 profile.
pub fn launch(exe: &Path, args: &[&str]) -> io::Result<()> {
    Command::new(exe)
        .args(args)
        .env_remove("WEBVIEW2_USER_DATA_FOLDER")
        .current_dir(exe.parent().unwrap_or(Path::new(".")))
        .spawn()
        .map(drop)
}

/// A folder can't be deleted by the program running from it: the uninstaller first
/// copies itself to the temporary folder and continues from there.
pub fn relaunch_from_temp(exe: &Path) -> io::Result<()> {
    let copy =
        std::env::temp_dir().join(format!("najm-studio-uninstall-{}.exe", std::process::id()));
    fs::copy(exe, &copy)?;
    launch(&copy, &[UNINSTALL_FLAG])
}

#[cfg(windows)]
fn shortcut(target: &Path, link: &Path) -> io::Result<()> {
    use windows::{
        Win32::{
            System::Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize, IPersistFile,
            },
            UI::Shell::{IShellLinkW, ShellLink},
        },
        core::{HSTRING, Interface},
    };
    let failed = |error: windows::core::Error| io::Error::other(error.message());
    // SAFETY: COM is initialised on this thread for the duration of the calls and every
    // pointer passed is an owned HSTRING that outlives the call.
    unsafe {
        let initialised = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| {
            let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            shell.SetPath(&HSTRING::from(target.as_os_str()))?;
            if let Some(dir) = target.parent() {
                shell.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
            }
            shell.SetDescription(&HSTRING::from(
                "Visuels SVG, Deneb et périodes pour Power BI",
            ))?;
            shell.SetIconLocation(&HSTRING::from(target.as_os_str()), 0)?;
            shell
                .cast::<IPersistFile>()?
                .Save(&HSTRING::from(link.as_os_str()), true)
        })();
        if initialised {
            CoUninitialize();
        }
        result.map_err(failed)
    }
}

#[cfg(windows)]
fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    use windows::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath},
    };
    // SAFETY: the returned buffer is read once, then freed with CoTaskMemFree as documented.
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as _));
        text.map(PathBuf::from)
    }
}

/// The real per-user layout of this Windows session.
#[cfg(windows)]
pub fn user_layout() -> Option<Layout> {
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs};
    let local = known_folder(&FOLDERID_LocalAppData)?;
    Some(Layout {
        dir: local.join("Programs").join(PRODUCT),
        start_menu: known_folder(&FOLDERID_Programs)?,
        desktop: known_folder(&FOLDERID_Desktop),
        settings: Some(local.join(WEBVIEW_DATA)),
        registry: Some(UNINSTALL_KEY),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox(name: &str) -> Layout {
        let root = std::env::temp_dir().join(format!("najm-setup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        Layout {
            dir: root.join("Programs").join(PRODUCT),
            start_menu: root.join("Start"),
            desktop: Some(root.join("Desktop")),
            settings: Some(root.join("settings")),
            registry: None,
        }
    }

    #[test]
    fn development_builds_and_installed_copies_run_the_app() {
        let layout = sandbox("mode");
        fs::create_dir_all(&layout.dir).unwrap();
        let downloaded = std::env::temp_dir().join("setup.exe");
        let none: Vec<OsString> = vec![];
        assert_eq!(mode(&none, &downloaded, &layout, false), Mode::App);
        assert_eq!(mode(&none, &downloaded, &layout, true), Mode::Install);
        assert_eq!(mode(&none, &layout.exe(), &layout, true), Mode::App);
        assert_eq!(
            mode(&["--app".into()], &downloaded, &layout, true),
            Mode::App
        );
        assert_eq!(
            mode(&[UNINSTALL_FLAG.into()], &layout.exe(), &layout, true),
            Mode::Uninstall
        );
        fs::remove_dir_all(layout.dir.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn install_update_and_uninstall_leave_nothing_behind() {
        let layout = sandbox("cycle");
        let root = layout.dir.parent().unwrap().parent().unwrap().to_path_buf();
        fs::create_dir_all(&root).unwrap();
        let source = root.join("setup.exe");
        fs::write(&source, b"v1").unwrap();

        install(&source, &layout, true, "0.1.0").unwrap();
        assert_eq!(fs::read(layout.exe()).unwrap(), b"v1");
        assert!(layout.start_menu.join("NAJM Studio.lnk").exists());
        assert!(
            layout
                .desktop
                .as_ref()
                .unwrap()
                .join("NAJM Studio.lnk")
                .exists()
        );

        // Update while the old copy is "open": it is renamed, then replaced.
        fs::write(&source, b"v2").unwrap();
        let open = fs::File::open(layout.exe()).unwrap();
        install(&source, &layout, false, "0.2.0").unwrap();
        drop(open);
        tidy(&layout);
        assert_eq!(fs::read(layout.exe()).unwrap(), b"v2");
        assert!(!layout.dir.join(OLD_EXE).exists());

        fs::create_dir_all(layout.settings.as_ref().unwrap()).unwrap();
        uninstall(&layout, false).unwrap();
        assert!(!layout.dir.exists());
        assert!(!layout.start_menu.join("NAJM Studio.lnk").exists());
        assert!(
            !layout
                .desktop
                .as_ref()
                .unwrap()
                .join("NAJM Studio.lnk")
                .exists()
        );
        assert!(!layout.settings.as_ref().unwrap().exists());
        fs::remove_dir_all(root).unwrap();
    }
}
