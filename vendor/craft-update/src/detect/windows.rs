//! Detecting an installed app on Windows from the uninstall registry and Program Files.

use std::path::PathBuf;

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};

use super::{App, InstallSource, Installed, exe_candidates, is_installer_entry, version};

const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

/// Reads the ProductVersion string from a program's VERSIONINFO, in the first language that
/// has one, without running the program or any other process.
pub fn executable_version(path: &std::path::Path) -> Option<crate::version::Version> {
    let path = dunce::canonicalize(path).ok()?;
    let info = winsafe::HVERSIONINFO::GetFileVersionInfo(path.to_str()?).ok()?;
    let listed = info.langs_and_cps().map(<[_]>::to_vec).unwrap_or_default();
    let product = string_tables(&listed).into_iter().find_map(|table| info.str_val(table, "ProductVersion").ok())?;
    version::parse(product.trim())
}

/// The string tables to look in: the languages the file lists, then U.S. English in UTF-16,
/// Windows-1252 and no code page, as .NET's `FileVersionInfo` also tries when a file lists none
/// or its listed one has no strings.
pub(crate) fn string_tables(listed: &[(winsafe::LANGID, winsafe::co::CP)]) -> Vec<(winsafe::LANGID, winsafe::co::CP)> {
    use winsafe::{LANGID, co};
    let us = LANGID::new(co::LANG::ENGLISH, co::SUBLANG::ENGLISH_US);
    listed.iter().copied().chain([(us, co::CP::UTF16), (us, co::CP::WINDOWS_1252), (us, co::CP::ACP)]).collect()
}

/// An MSI install found in the registry.
pub struct MsiInstall {
    /// The product code, the registry key name under the uninstall list.
    pub product_code: String,
    /// The version the entry reports, when it has a readable one.
    pub version: Option<crate::version::Version>,
    /// The app's executable in the install folder, when it can be found.
    pub exe: Option<PathBuf>,
}

/// Every Windows Installer entry for `app`, newest first.
pub fn msi_installs(app: &App) -> Vec<MsiInstall> {
    let mut out = Vec::new();
    for (hive, flags) in [(HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY), (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY), (HKEY_CURRENT_USER, 0)] {
        let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(UNINSTALL, KEY_READ | flags) else { continue };
        for code in root.enum_keys().flatten() {
            let Ok(key) = root.open_subkey_with_flags(&code, KEY_READ | flags) else { continue };
            let name: String = key.get_value("DisplayName").unwrap_or_default();
            let publisher: String = key.get_value("Publisher").unwrap_or_default();
            if !is_installer_entry(app, &name, &publisher) || out.iter().any(|m: &MsiInstall| m.product_code == code) {
                continue;
            }
            let version = key.get_value::<String, _>("DisplayVersion").ok().and_then(|v| version::parse(&v));
            let location: String = key.get_value("InstallLocation").unwrap_or_default();
            // Windows Installer's own entry for a per-user install often has no `InstallLocation`;
            // the package's `Craft.<id>` entry (see craft_entry_location) always does.
            let location = if location.is_empty() { craft_entry_location(&root, flags, app).unwrap_or_default() } else { location };
            let exe = exe_path(app, (!location.is_empty()).then(|| PathBuf::from(location)).or_else(|| install_dir(app)));
            out.push(MsiInstall { product_code: code, version, exe });
        }
    }
    out.sort_by(|a, b| match (&b.version, &a.version) {
        (Some(x), Some(y)) => version::compare(x, y),
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    });
    out
}

/// The folder the app's MSI remembers for its next upgrade, which is where it went when the
/// launcher chose the folder.
fn install_dir(app: &App) -> Option<PathBuf> {
    // Per machine the package writes this under HKEY_LOCAL_MACHINE, per user under HKEY_CURRENT_USER.
    [(HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY), (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY), (HKEY_CURRENT_USER, 0)].into_iter().find_map(
        |(hive, flags)| {
            app.names().find_map(|name| {
                let key = RegKey::predef(hive).open_subkey_with_flags(format!(r"SOFTWARE\{name}"), KEY_READ | flags).ok()?;
                key.get_value::<String, _>("InstallDir").ok().filter(|d| !d.is_empty()).map(PathBuf::from)
            })
        },
    )
}

/// The `InstallLocation` of the package's own `Craft.<id>` uninstall entry in `root`. Its display
/// name carries a "(Craft Apps)" suffix, so [`is_installer_entry`] never matches it, but it always
/// names the folder the package was installed to.
fn craft_entry_location(root: &RegKey, flags: u32, app: &App) -> Option<String> {
    app.stems().find_map(|stem| {
        let key = root.open_subkey_with_flags(format!("Craft.{stem}"), KEY_READ | flags).ok()?;
        key.get_value::<String, _>("InstallLocation").ok().filter(|l| !l.is_empty())
    })
}

/// The app's exe: from `App Paths`, the install folder, Program Files, or per-user default folders.
fn exe_path(app: &App, location: Option<PathBuf>) -> Option<PathBuf> {
    for stem in app.stems() {
        let app_paths = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{stem}.exe");
        for (hive, flags) in [(HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY), (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY), (HKEY_CURRENT_USER, 0)] {
            if let Ok(key) = RegKey::predef(hive).open_subkey_with_flags(&app_paths, KEY_READ | flags)
                && let Ok(path) = key.get_value::<String, _>("")
            {
                let p = PathBuf::from(path.trim_matches('"'));
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    let mut roots = Vec::new();
    for var in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(pf) = std::env::var_os(var) {
            roots.push(PathBuf::from(pf));
        }
    }
    let mut candidates = exe_candidates(app, location.as_deref(), &roots);
    if let Some(local) = crate::folders::data_local_dir() {
        for name in app.names() {
            for dir in crate::msi_migrate::default_folders(&local, name) {
                for stem in app.stems() {
                    candidates.push(dir.join(format!("{stem}.exe")));
                }
            }
        }
    }
    candidates.into_iter().find(|p| p.exists())
}

/// The newest MSI install of `app` registered with the Windows Installer, if any.
pub fn detect(app: &App) -> Option<Installed> {
    let m = msi_installs(app).into_iter().next()?;
    Some(Installed {
        version: m.version,
        source: InstallSource::Msi,
        location: m.exe.map_or_else(|| app.name.to_string(), |p| p.display().to_string()),
        package: Some(m.product_code),
        externally_managed: false,
        origin: None,
        installation: None,
    })
}
