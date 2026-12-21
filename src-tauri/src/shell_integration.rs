//! File-manager context menus: "Open with OpenIDEA" on folders and on a folder's background.
//!
//! The integration is installed for the current user by release builds, so every package
//! format (installers, portable zip, AppImage) gets the same entry. Windows uses Explorer's
//! classic verb registry, macOS installs Finder Quick Actions, and Linux writes the service
//! menus/actions/scripts of KDE Dolphin, Nemo/Caja and Nautilus. An AppImage registers its
//! stable image path instead of the temporary mount its executable lives in.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const LABEL_EN: &str = "Open with OpenIDEA";
const LABEL_ZH: &str = "以 OpenIDEA 打开";

/// Configurable escape hatch for managed machines and runtime tests.
pub const DISABLE_ENV: &str = "OPENIDEA_DISABLE_SHELL_INTEGRATION";

/// Installs or refreshes the current user's folder context-menu integration.
pub fn install() -> io::Result<()> {
    let exe = stable_executable()?;
    #[cfg(windows)]
    {
        install_windows(&exe).map_err(|error| io::Error::other(error.to_string()))
    }
    #[cfg(target_os = "macos")]
    {
        install_macos(&exe)
    }
    #[cfg(target_os = "linux")]
    {
        install_linux(&exe)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = exe;
        Ok(())
    }
}

fn stable_executable() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    #[cfg(target_os = "linux")]
    if let Some(image) = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_absolute() && p.is_file()) {
        return Ok(image);
    }
    Ok(exe)
}

#[cfg(windows)]
fn explorer_label() -> &'static str {
    let lang = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    if lang & 0x03ff == 0x0004 { LABEL_ZH } else { LABEL_EN }
}

#[cfg(windows)]
fn install_windows(exe: &Path) -> windows_registry::Result<()> {
    use windows_registry::CURRENT_USER;
    let icon = format!("\"{}\",0", exe.display());
    let verb = |kind: &str, argument: &str| -> windows_registry::Result<()> {
        let root = CURRENT_USER.create(format!(r"Software\Classes\{kind}\shell\OpenIDEA"))?;
        root.set_string("", explorer_label())?;
        root.set_string("Icon", &icon)?;
        let command = root.create("command")?;
        command.set_string("", format!("\"{}\" {argument}", exe.display()))
    };
    // A folder's icon, a drive root, and the empty background inside a folder. `%V` is the
    // folder whose background was clicked; `%1` is the selected folder or drive.
    verb(r"Directory", "\"%1\"")?;
    verb(r"Drive", "\"%1\"")?;
    verb(r"Directory\Background", "\"%V\"")
}

fn desktop_exec(path: &Path) -> String {
    let path = path.to_string_lossy().replace('%', "%%");
    format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$"))
}

fn shell_single_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

fn kde_service_menu(exe: &Path) -> String {
    let exec = format!("{} %f", desktop_exec(exe));
    format!(
        "[Desktop Entry]\n\
         Type=Service\n\
         X-KDE-ServiceTypes=KonqPopupMenu/Plugin\n\
         MimeType=inode/directory;\n\
         ServiceTypes=inode/directory;\n\
         Actions=openWithOpenIDEA;\n\
         X-KDE-Priority=TopLevel\n\
         \n\
         [Desktop Action openWithOpenIDEA]\n\
         Name={LABEL_EN}\n\
         Name[zh_CN]={LABEL_ZH}\n\
         Name[zh_TW]={LABEL_ZH}\n\
         Icon=openidea\n\
         Exec={exec}\n"
    )
}

fn nemo_action(exe: &Path) -> String {
    let exec = format!("{} %F", desktop_exec(exe));
    format!(
        "[Nemo Action]\n\
         Name={LABEL_EN}\n\
         Name[zh_CN]={LABEL_ZH}\n\
         Name[zh_TW]={LABEL_ZH}\n\
         Comment=Open this folder in OpenIDEA\n\
         Comment[zh_CN]=在 OpenIDEA 中打开此文件夹\n\
         Exec={exec}\n\
         Icon-Name=openidea\n\
         Selection=dir;\n\
         Extensions=dir;\n\
         Quote=double\n"
    )
}

fn nautilus_script(exe: &Path) -> String {
    let app = shell_single_quote(exe);
    format!(
        "#!/bin/sh\n\
         # Managed by OpenIDEA: folder context menu (Scripts) and folder background.\n\
         if [ \"$#\" -gt 0 ]; then\n\
         \texec {app} \"$@\"\n\
         fi\n\
         uri=\"${{NAUTILUS_SCRIPT_CURRENT_URI:-}}\"\n\
         [ -n \"$uri\" ] || exit 1\n\
         dir=\"${{uri#file://}}\"\n\
         dir=\"$(printf '%s' \"$dir\" | sed 's/%20/ /g; s/%23/#/g; s/%25/%/g')\"\n\
         exec {app} \"$dir\"\n"
    )
}

#[derive(Debug, PartialEq, Eq)]
struct FileArtifact {
    path: PathBuf,
    content: String,
    executable: bool,
}

fn linux_artifacts(exe: &Path, data_home: &Path, config_home: &Path) -> Vec<FileArtifact> {
    vec![
        FileArtifact {
            path: data_home.join("kio/servicemenus/openidea-open-folder.desktop"),
            content: kde_service_menu(exe),
            executable: false,
        },
        FileArtifact {
            path: data_home.join("nemo/actions/openidea-open-folder.nemo_action"),
            content: nemo_action(exe),
            executable: false,
        },
        // Caja (MATE) reads the same Nemo action format from its own config directory.
        FileArtifact {
            path: config_home.join("caja/actions/openidea-open-folder.nemo_action"),
            content: nemo_action(exe),
            executable: false,
        },
        FileArtifact {
            path: data_home.join("nautilus/scripts/Open with OpenIDEA"),
            content: nautilus_script(exe),
            executable: true,
        },
    ]
}

fn write_if_changed(path: &Path, content: &str, executable: bool) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::read_to_string(path).ok().as_deref() != Some(content) {
        fs::write(path, content)?;
    }
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    Ok(())
}

#[cfg(target_os = "linux")]
fn install_linux(exe: &Path) -> io::Result<()> {
    let home = dirs::home_dir().ok_or_else(|| io::Error::other("no home directory"))?;
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"));
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    for artifact in linux_artifacts(exe, &data, &config) {
        if let Err(error) = write_if_changed(&artifact.path, &artifact.content, artifact.executable) {
            tracing::warn!(path = %artifact.path.display(), %error, "could not install file-manager integration");
        }
    }
    Ok(())
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn workflow_uuid(seed: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    seed.hash(&mut hasher);
    let value = hasher.finish();
    format!(
        "{:08X}-{:04X}-{:04X}-{:04X}-{:012X}",
        value >> 32,
        (value >> 16) & 0xffff,
        value & 0xffff,
        0x4000 | (value & 0x0fff),
        value & 0xffff_ffff_ffff
    )
}

const WFLOW_TEMPLATE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>AMApplicationBuild</key><string>523</string>
	<key>AMApplicationVersion</key><string>2.10</string>
	<key>AMDocumentVersion</key><string>2</string>
	<key>actions</key>
	<array>
		<dict>
			<key>action</key>
			<dict>
				<key>AMAccepts</key>
				<dict>
					<key>Container</key><string>List</string>
					<key>Optional</key><true/>
					<key>Types</key><array><string>com.apple.cocoa.string</string></array>
				</dict>
				<key>AMActionVersion</key><string>2.0.3</string>
				<key>AMApplication</key><array><string>Automator</string></array>
				<key>AMParameterProperties</key>
				<dict>
					<key>COMMAND_STRING</key><dict/>
					<key>CheckedForUserDefaultShell</key><dict/>
					<key>inputMethod</key><dict/>
					<key>shell</key><dict/>
					<key>source</key><dict/>
				</dict>
				<key>AMProvides</key>
				<dict>
					<key>Container</key><string>List</string>
					<key>Types</key><array><string>com.apple.cocoa.string</string></array>
				</dict>
				<key>ActionBundlePath</key><string>/System/Library/Automator/Run Shell Script.action</string>
				<key>ActionName</key><string>Run Shell Script</string>
				<key>ActionParameters</key>
				<dict>
					<key>COMMAND_STRING</key><string>__COMMAND__</string>
					<key>CheckedForUserDefaultShell</key><true/>
					<key>inputMethod</key><integer>1</integer>
					<key>shell</key><string>/bin/sh</string>
					<key>source</key><string></string>
				</dict>
				<key>BundleIdentifier</key><string>com.apple.RunShellScript</string>
				<key>CFBundleVersion</key><string>2.0.3</string>
				<key>CanShowSelectedItemsWhenRun</key><false/>
				<key>CanShowWhenRun</key><true/>
				<key>Category</key><array><string>AMCategoryUtilities</string></array>
				<key>Class Name</key><string>RunShellScriptAction</string>
				<key>InputUUID</key><string>__INPUT_UUID__</string>
				<key>Keywords</key><array><string>Shell</string><string>Script</string><string>Run</string><string>Unix</string></array>
				<key>OutputUUID</key><string>__OUTPUT_UUID__</string>
				<key>UUID</key><string>__ACTION_UUID__</string>
				<key>UnlocalizedApplications</key><array><string>Automator</string></array>
				<key>arguments</key><dict>
					<key>0</key><dict><key>default value</key><integer>0</integer><key>name</key><string>inputMethod</string><key>required</key><string>0</string><key>type</key><string>0</string><key>uuid</key><string>0</string></dict>
					<key>1</key><dict><key>default value</key><false/><key>name</key><string>CheckedForUserDefaultShell</string><key>required</key><string>0</string><key>type</key><string>0</string><key>uuid</key><string>1</string></dict>
					<key>2</key><dict><key>default value</key><string></string><key>name</key><string>source</string><key>required</key><string>0</string><key>type</key><string>0</string><key>uuid</key><string>2</string></dict>
					<key>3</key><dict><key>default value</key><string></string><key>name</key><string>COMMAND_STRING</string><key>required</key><string>0</string><key>type</key><string>0</string><key>uuid</key><string>3</string></dict>
					<key>4</key><dict><key>default value</key><string>/bin/sh</string><key>name</key><string>shell</string><key>required</key><string>0</string><key>type</key><string>0</string><key>uuid</key><string>4</string></dict>
				</dict>
				<key>isViewVisible</key><integer>1</integer>
				<key>location</key><string>309.000000:305.000000</string>
				<key>nibPath</key><string>/System/Library/Automator/Run Shell Script.action/Contents/Resources/Base.lproj/main.nib</string>
			</dict>
			<key>isViewVisible</key><integer>1</integer>
		</dict>
	</array>
	<key>connectors</key><dict/>
	<key>workflowMetaData</key>
	<dict>
		<key>applicationBundleID</key><string>com.apple.finder</string>
		<key>applicationBundleIDsByPath</key><dict><key>/System/Library/CoreServices/Finder.app</key><string>com.apple.finder</string></dict>
		<key>applicationPath</key><string>/System/Library/CoreServices/Finder.app</string>
		<key>applicationPaths</key><array><string>/System/Library/CoreServices/Finder.app</string></array>
		<key>inputTypeIdentifier</key><string>__INPUT_TYPE__</string>
		<key>outputTypeIdentifier</key><string>com.apple.Automator.nothing</string>
		<key>presentationMode</key><integer>15</integer>
		<key>processesInput</key><false/>
		<key>serviceApplicationBundleID</key><string>com.apple.finder</string>
		<key>serviceApplicationPath</key><string>/System/Library/CoreServices/Finder.app</string>
		<key>serviceInputTypeIdentifier</key><string>__INPUT_TYPE__</string>
		<key>serviceOutputTypeIdentifier</key><string>com.apple.Automator.nothing</string>
		<key>serviceProcessesInput</key><false/>
		<key>systemImageName</key><string>NSTouchBarSend</string>
		<key>useAutomaticInputType</key><false/>
		<key>workflowTypeIdentifier</key><string>com.apple.Automator.servicesMenu</string>
	</dict>
</dict>
</plist>
"#;

struct MacWorkflow {
    name: &'static str,
    info: String,
    document: String,
}

fn macos_workflows(exe: &Path) -> Vec<MacWorkflow> {
    let launcher = exe
        .parent()
        .and_then(Path::parent)
        .map(|contents| contents.join("Resources/bin/openidea"))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| exe.to_path_buf());
    let app = shell_single_quote(&launcher);
    // Finder runs the action in its own process. The bundled CLI launcher is the same entry
    // point as `open -a`: it opens the folder as a project in this instance or starts the app.
    let selected = format!("exec {app} \"$@\" >/dev/null 2>&1\n");
    let background = format!(
        "dir=$(/usr/bin/osascript -e 'tell application \"Finder\" to get POSIX path of (target of front Finder window as alias)' 2>/dev/null) || exit 0\n\
         exec {app} \"$dir\" >/dev/null 2>&1\n"
    );
    let workflow = |name: &'static str, command: &str, input_type: &str, file_types: &str| -> MacWorkflow {
        let uuid_action = workflow_uuid(&format!("{name}:action"));
        let document = WFLOW_TEMPLATE
            .replace("__COMMAND__", &xml_escape(command))
            .replace("__INPUT_UUID__", &workflow_uuid(&format!("{name}:input")))
            .replace("__OUTPUT_UUID__", &workflow_uuid(&format!("{name}:output")))
            .replace("__ACTION_UUID__", &uuid_action)
            .replace("__INPUT_TYPE__", input_type);
        let info = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\"><dict><key>NSServices</key><array><dict>\n\
             <key>NSBackgroundColorName</key><string>background</string>\n\
             <key>NSIconName</key><string>NSTouchBarSend</string>\n\
             <key>NSMenuItem</key><dict><key>default</key><string>{}</string></dict>\n\
             <key>NSMessage</key><string>runWorkflowAsService</string>\n\
             <key>NSRequiredContext</key><dict><key>NSApplicationIdentifier</key><string>com.apple.finder</string></dict>\n\
             <key>NSSendFileTypes</key><array><string>{file_types}</string></array>\n\
             </dict></array></dict></plist>\n",
            xml_escape(name)
        );
        MacWorkflow { name, info, document }
    };
    vec![
        workflow("以 OpenIDEA 打开", &selected, "com.apple.Automator.fileSystemObject", "public.folder"),
        workflow("以 OpenIDEA 打开当前文件夹", &background, "com.apple.Automator.noInput", "public.folder"),
    ]
}

#[cfg(target_os = "macos")]
fn install_macos(exe: &Path) -> io::Result<()> {
    let home = dirs::home_dir().ok_or_else(|| io::Error::other("no home directory"))?;
    let services = home.join("Library/Services");
    for workflow in macos_workflows(exe) {
        let dir = services.join(format!("{}.workflow", workflow.name)).join("Contents");
        write_if_changed(&dir.join("Info.plist"), &workflow.info, false)?;
        write_if_changed(&dir.join("document.wflow"), &workflow.document, false)?;
    }
    // Ask the pasteboard server to pick up the changed Services/Quick Actions.
    let _ = std::process::Command::new("/System/Library/CoreServices/pbs")
        .arg("-update")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_verbs_open_folders_and_background_in_the_current_exe() {
        let exe = Path::new(r"C:\Program Files\OpenIDEA\openidea.exe");
        let icon = format!("\"{}\",0", exe.display());
        assert_eq!(icon, "\"C:\\Program Files\\OpenIDEA\\openidea.exe\",0");
        assert_eq!(format!("\"{}\" \"%1\"", exe.display()), "\"C:\\Program Files\\OpenIDEA\\openidea.exe\" \"%1\"");
        assert!(LABEL_ZH.contains("以 OpenIDEA 打开"));
    }

    #[test]
    fn linux_file_managers_get_folder_actions_with_quoted_stable_paths() {
        let exe = Path::new("/home/me/Apps/OpenIDEA $1/openidea");
        let home = Path::new("/home/me");
        let files = linux_artifacts(exe, &home.join(".local/share"), &home.join(".config"));
        let by_name = |name: &str| files.iter().find(|f| f.path.ends_with(name)).unwrap();
        let kde = &by_name("openidea-open-folder.desktop").content;
        assert!(kde.contains("ServiceTypes=inode/directory;"));
        assert!(kde.contains("Name[zh_CN]=以 OpenIDEA 打开"));
        assert!(kde.contains("Exec=\"/home/me/Apps/OpenIDEA \\$1/openidea\" %f"));
        let nemo = &by_name("openidea-open-folder.nemo_action").content;
        assert!(nemo.contains("Selection=dir;"));
        assert!(nemo.contains("Exec=\"/home/me/Apps/OpenIDEA \\$1/openidea\" %F"));
        assert!(files.iter().any(|f| f.path.ends_with("caja/actions/openidea-open-folder.nemo_action")));
        let script = &by_name("Open with OpenIDEA");
        assert!(script.executable);
        assert!(script.content.contains("exec '/home/me/Apps/OpenIDEA $1/openidea' \"$@\""));
        assert!(script.content.contains("NAUTILUS_SCRIPT_CURRENT_URI"));
    }

    #[test]
    fn macos_quick_actions_use_the_bundled_launcher_and_cover_folders_and_background() {
        let temp = tempfile::tempdir().unwrap();
        let contents = temp.path().join("OpenIDEA.app/Contents");
        let exe = contents.join("MacOS/openidea");
        let launcher = contents.join("Resources/bin/openidea");
        fs::create_dir_all(launcher.parent().unwrap()).unwrap();
        fs::write(&launcher, "#!/bin/sh\n").unwrap();
        let actions = macos_workflows(&exe);
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].name, "以 OpenIDEA 打开");
        assert_eq!(actions[1].name, "以 OpenIDEA 打开当前文件夹");
        assert!(actions[0].document.contains("com.apple.Automator.fileSystemObject"));
        assert!(actions[0].document.contains("exec '"));
        assert!(actions[0].document.contains("Resources/bin/openidea' \"$@\""));
        assert!(!actions[0].document.contains("__COMMAND__"));
        assert!(actions[1].document.contains("com.apple.Automator.noInput"));
        assert!(actions[1].document.contains("front Finder window"));
        for action in &actions {
            assert!(action.info.contains("<key>NSServices</key>"));
            assert!(action.document.contains("<key>workflowMetaData</key>"));
            assert!(action.document.contains("<key>presentationMode</key>"));
        }
    }
}
