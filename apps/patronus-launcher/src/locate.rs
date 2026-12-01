//! Finding an installed app's program file when detection didn't hand back a usable path.
//!
//! The update library finds a Windows install through the registry. When none of the places it
//! knows hold the install folder it can only say "installed" with the app's *name* as the location,
//! and everything that needs the real file (Open, checking the app isn't running, updating in
//! place) then fails. This looks in the folders the installer actually uses, so the answer is a real
//! file or an honest "not found".

use std::path::{Path, PathBuf};

use craft_update::{App, Installed};

/// The folder the Patronus installer puts every app under, inside `Programs`.
const SUITE_FOLDER: &str = "Patronus";

/// Every place an installer puts `app`'s program file, best first: for this account
/// (`%LOCALAPPDATA%\Programs\Patronus\<App>`, then the older `Programs\<App>`), then for everyone
/// (under each Program Files folder), under every name and program file name the app has had.
pub fn program_file_candidates(app: &App, local_app_data: Option<&Path>, program_files: &[PathBuf]) -> Vec<PathBuf> {
    let mut folders = Vec::new();
    for name in app.names() {
        if let Some(local) = local_app_data {
            let programs = local.join("Programs");
            folders.push(programs.join(SUITE_FOLDER).join(name));
            folders.push(programs.join(name));
        }
        for root in program_files {
            folders.push(root.join(SUITE_FOLDER).join(name));
            folders.push(root.join(name));
        }
    }
    folders.iter().flat_map(|folder| app.stems().map(move |stem| folder.join(format!("{stem}.exe")))).collect()
}

/// The program file for `detected` (what the library reported) or, failing that, the first of
/// `candidates` that exists.
pub fn find_program_file(app: &App, detected: &str, candidates: &[PathBuf]) -> Option<PathBuf> {
    let detected = Path::new(detected);
    if detected.is_file() {
        return Some(detected.to_path_buf());
    }
    if detected.is_dir()
        && let Some(found) = app.stems().map(|stem| detected.join(format!("{stem}.exe"))).find(|p| p.is_file())
    {
        return Some(found);
    }
    candidates.iter().find(|p| p.is_file()).cloned()
}

/// `(LOCALAPPDATA, every Program Files folder)` from the environment. Empty off Windows.
fn windows_roots() -> (Option<PathBuf>, Vec<PathBuf>) {
    if !cfg!(windows) {
        return (None, Vec::new());
    }
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut program_files = Vec::new();
    for name in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(path) = var(name)
            && !program_files.contains(&path)
        {
            program_files.push(path);
        }
    }
    (var("LOCALAPPDATA"), program_files)
}

/// The places [`with_program_file`] looks, for an error message.
pub fn searched_folders(app: &App) -> Vec<PathBuf> {
    let (local, program_files) = windows_roots();
    let mut folders: Vec<PathBuf> = Vec::new();
    for file in program_file_candidates(app, local.as_deref(), &program_files) {
        if let Some(folder) = file.parent()
            && !folders.iter().any(|f| f == folder)
        {
            folders.push(folder.to_path_buf());
        }
    }
    folders
}

/// `installed` with its location replaced by the real program file when one can be found. Only
/// does anything on Windows, where the library's location can be a bare name.
pub fn with_program_file(app: &App, installed: Installed) -> Installed {
    if !cfg!(windows) {
        return installed;
    }
    let (local, program_files) = windows_roots();
    match find_program_file(app, &installed.location, &program_file_candidates(app, local.as_deref(), &program_files)) {
        Some(file) => Installed { location: file.to_string_lossy().into_owned(), ..installed },
        None => installed,
    }
}

/// Whether the program file of `installed` exists, so it can be started. Always true off Windows,
/// where the location can be something other than a file (a Flatpak id, a bundle).
pub fn is_launchable(installed: &Installed) -> bool {
    !cfg!(windows) || Path::new(&installed.location).is_file()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use patronus_release::APPS;

    fn first() -> &'static App {
        APPS.first().unwrap()
    }

    /// A scratch folder that is removed afterwards.
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("patronus-locate-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn file(&self, relative: &str) -> PathBuf {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "exe").unwrap();
            path
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_bare_app_name_is_resolved_to_the_per_user_install_for_every_app() {
        for app in APPS.iter() {
            let dir = Scratch::new(&format!("bare-{}", app.id));
            let exe = dir.file(&format!(r"Local/Programs/Patronus/{}/{}.exe", app.name, app.id));
            let candidates = program_file_candidates(app, Some(&dir.0.join("Local")), &[]);
            // What the library reports when it couldn't find the file: the name, not a path.
            assert_eq!(find_program_file(app, app.name, &candidates), Some(exe), "{}", app.name);
        }
    }

    #[test]
    fn an_existing_file_is_kept_as_it_is() {
        let app = first();
        let dir = Scratch::new("keep");
        let exe = dir.file(&format!("elsewhere/{}.exe", app.id));
        let other = dir.file(&format!("Local/Programs/Patronus/{}/{}.exe", app.name, app.id));
        let candidates = program_file_candidates(app, Some(&dir.0.join("Local")), &[]);
        assert_eq!(find_program_file(app, exe.to_str().unwrap(), &candidates), Some(exe));
        assert!(other.exists());
    }

    #[test]
    fn an_install_folder_is_searched_for_the_program_file() {
        let app = first();
        let dir = Scratch::new("folder");
        let exe = dir.file(&format!("chosen/{}.exe", app.id));
        assert_eq!(find_program_file(app, dir.0.join("chosen").to_str().unwrap(), &[]), Some(exe));
    }

    #[test]
    fn the_older_folder_and_a_former_program_name_are_found_too() {
        let app = first(); // Patronus Design, once DesignCraft
        let dir = Scratch::new("older");
        let exe = dir.file(r"Local/Programs/Patronus Design/designcraft.exe");
        let candidates = program_file_candidates(app, Some(&dir.0.join("Local")), &[]);
        assert_eq!(find_program_file(app, app.name, &candidates), Some(exe));
    }

    #[test]
    fn an_install_for_everyone_is_found_after_the_per_user_places() {
        let app = first();
        let dir = Scratch::new("everyone");
        let exe = dir.file(&format!("PF/Patronus/{}/{}.exe", app.name, app.id));
        let candidates = program_file_candidates(app, Some(&dir.0.join("Local")), &[dir.0.join("PF")]);
        assert_eq!(find_program_file(app, app.name, &candidates), Some(exe));
    }

    #[test]
    fn the_per_user_install_wins_over_one_for_everyone() {
        let app = first();
        let dir = Scratch::new("order");
        let mine = dir.file(&format!("Local/Programs/Patronus/{}/{}.exe", app.name, app.id));
        dir.file(&format!("PF/Patronus/{}/{}.exe", app.name, app.id));
        let candidates = program_file_candidates(app, Some(&dir.0.join("Local")), &[dir.0.join("PF")]);
        assert_eq!(find_program_file(app, app.name, &candidates), Some(mine));
    }

    #[test]
    fn nothing_found_is_none_and_candidates_never_leave_the_given_roots() {
        let app = first();
        let dir = Scratch::new("none");
        let (local, pf) = (dir.0.join("Local"), dir.0.join("PF"));
        let candidates = program_file_candidates(app, Some(&local), std::slice::from_ref(&pf));
        assert_eq!(find_program_file(app, app.name, &candidates), None);
        assert!(candidates.iter().all(|c| c.starts_with(&local) || c.starts_with(&pf)), "{candidates:?}");
        assert!(candidates.iter().all(|c| c.extension().is_some_and(|e| e == "exe")), "{candidates:?}");
    }
}
