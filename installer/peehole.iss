#ifndef AppVersion
  #error AppVersion must be supplied by the packaging script
#endif

#define AppName "PeeHole"
#define AppPublisher "P8labs"
#define AppURL "https://p8labs.in"
#define AppRepository "https://github.com/priyanshupz/peehole"
#define AppExeName "PeeHole.exe"

[Setup]
AppId={{E57C3E89-9B72-4D14-AB87-934E8D234F10}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}

AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppRepository}/issues
AppUpdatesURL={#AppRepository}/releases

DefaultDirName={localappdata}\Programs\PeeHole
DefaultGroupName=PeeHole

PrivilegesRequired=lowest
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableWelcomePage=yes
DisableReadyPage=no

ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

MinVersion=10.0.17763

UsePreviousAppDir=yes
UsePreviousGroup=yes
UsePreviousTasks=yes

OutputDir=..\dist
OutputBaseFilename=PeeHole-v{#AppVersion}-windows-x64-setup

SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#AppExeName}
UninstallDisplayName={#AppName}

Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern

CloseApplications=yes
CloseApplicationsFilter=*.exe
RestartApplications=no

Uninstallable=yes
CreateUninstallRegKey=yes

SetupLogging=yes

VersionInfoCompany={#AppPublisher}
VersionInfoDescription=PeeHole Installer
VersionInfoProductName={#AppName}
VersionInfoProductTextVersion={#AppVersion}
VersionInfoTextVersion={#AppVersion}

[Languages]
Name: "english"; \
    MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; \
    Description: "Create a desktop shortcut"; \
    GroupDescription: "Additional shortcuts:"; \
    Flags: unchecked

Name: "startup"; \
    Description: "Launch PeeHole when Windows starts"; \
    GroupDescription: "Startup:"; \
    Flags: unchecked

[Files]
Source: "..\dist\portable\*"; \
    DestDir: "{app}"; \
    Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\PeeHole"; \
    Filename: "{app}\{#AppExeName}"; \
    WorkingDir: "{app}"

Name: "{autodesktop}\PeeHole"; \
    Filename: "{app}\{#AppExeName}"; \
    WorkingDir: "{app}"; \
    Tasks: desktopicon

[Registry]
; Register the application executable
Root: HKCU; \
    Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\PeeHole.exe"; \
    ValueType: string; \
    ValueName: ""; \
    ValueData: "{app}\{#AppExeName}"; \
    Flags: uninsdeletekey

; Enable launch on startup
Root: HKCU; \
    Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; \
    ValueType: string; \
    ValueName: "PeeHole"; \
    ValueData: """{app}\{#AppExeName}"""; \
    Tasks: startup; \
    Flags: uninsdeletevalue

; Disable launch on startup
Root: HKCU; \
    Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; \
    ValueType: none; \
    ValueName: "PeeHole"; \
    Tasks: not startup; \
    Flags: deletevalue

; Installation metadata
Root: HKCU; \
    Subkey: "Software\P8labs\PeeHole"; \
    ValueType: string; \
    ValueName: "InstallPath"; \
    ValueData: "{app}"; \
    Flags: uninsdeletekey

Root: HKCU; \
    Subkey: "Software\P8labs\PeeHole"; \
    ValueType: string; \
    ValueName: "Version"; \
    ValueData: "{#AppVersion}"

[Run]
Filename: "{app}\{#AppExeName}"; \
    Description: "Launch PeeHole"; \
    WorkingDir: "{app}"; \
    Flags: nowait postinstall skipifsilent

Filename: "{app}\{#AppExeName}"; \
    WorkingDir: "{app}"; \
    Flags: nowait skipifnotsilent; \
    Check: IsAutomaticUpdate


[Code]

function IsAutomaticUpdate(): Boolean;
begin
    Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;