; Nazzel — per-user installer (no admin prompt).
#define AppName "Nazzel"
#define AppVersion "0.1.1"
#define AppPublisher "Nazzel"
#define AppExe "nazzel.exe"

[Setup]
AppId={{6D2F5A1C-3B77-4C2E-9F41-7A1B0C5D9E23}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppSupportURL=https://github.com/brahimzannouti18-tech/nazzel
DefaultDirName={localappdata}\Nazzel
DefaultGroupName=Nazzel
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputBaseFilename=Nazzel-Setup-{#AppVersion}
OutputDir=Output
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
SetupIconFile=src-tauri\icons\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startup"; Description: "Start Nazzel when Windows starts"; GroupDescription: "Startup:"; Flags: unchecked

[Files]
Source: "src-tauri\target\release\nazzel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "src-tauri\icons\icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "src-tauri\bin\yt-dlp.exe"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "src-tauri\bin\ffmpeg.exe"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "src-tauri\bin\ffprobe.exe"; DestDir: "{app}\bin"; Flags: ignoreversion

[Icons]
Name: "{group}\Nazzel"; Filename: "{app}\{#AppExe}"
Name: "{group}\{cm:UninstallProgram,Nazzel}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Nazzel"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; \
  ValueName: "Nazzel"; ValueData: """{app}\{#AppExe}"""; Flags: uninsdeletevalue; Tasks: startup

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,Nazzel}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\cache"
