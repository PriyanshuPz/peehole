#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#define AppName "PeeHole"
#define AppPublisher "P8labs"
#define AppURL "https://p8labs.in"
#define AppExeName "PeeHole.exe"

[Setup]
AppId={{E57C3E89-9B72-4D14-AB87-934E8D234F10}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}

DefaultDirName={localappdata}\Programs\PeeHole
DefaultGroupName=PeeHole

DisableProgramGroupPage=yes
PrivilegesRequired=lowest

ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

OutputDir=..\dist
OutputBaseFilename=PeeHole-v{#AppVersion}-windows-x64-setup

SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#AppExeName}
UninstallDisplayName={#AppName}

Compression=lzma2
SolidCompression=yes
WizardStyle=modern

CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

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
    Filename: "{app}\{#AppExeName}"

Name: "{autodesktop}\PeeHole"; \
    Filename: "{app}\{#AppExeName}"; \
    Tasks: desktopicon

[Registry]
Root: HKCU; \
    Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; \
    ValueType: string; \
    ValueName: "PeeHole"; \
    ValueData: """{app}\{#AppExeName}"""; \
    Tasks: startup; \
    Flags: uninsdeletevalue

Root: HKCU; \
    Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; \
    ValueType: none; \
    ValueName: "PeeHole"; \
    Tasks: not startup; \
    Flags: deletevalue

[Run]
Filename: "{app}\{#AppExeName}"; \
    Description: "Launch PeeHole"; \
    Flags: nowait postinstall skipifsilent