; BusinessPOS — Inno Setup script
; Build:  cargo build --release
;         iscc installer\BusinessPOS.iss

#define MyAppName "BusinessPOS"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "BusinessPOS"
#define MyAppExeName "businesspos.exe"

[Setup]
AppId={{7C4B1E62-3A9D-4E5B-9F21-58A0D6C2B7E4}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
SetupIconFile=..\assets\businesspos.ico
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputBaseFilename=BusinessPOS-Setup
OutputDir=dist
Compression=lzma2
SolidCompression=yes
; Per-user install: no UAC prompt, works on a counter machine without admin rights
PrivilegesRequired=lowest
WizardStyle=modern
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
; Single self-contained binary; data lives in %LOCALAPPDATA%\BusinessPOS (per-user, no admin needed at runtime)
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{userdesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent
