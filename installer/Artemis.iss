#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#define AppName "Artemis"
#define AppExeName "artemis.exe"

[Setup]
AppId={{C9B9E6F3-2D82-4D3C-9C3F-8C34D0AC19B2}}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=NeonSamurai
AppPublisherURL=https://github.com/TrueNeonSamurai
AppSupportURL=https://github.com/TrueNeonSamurai/Artemis/issues
AppUpdatesURL=https://github.com/TrueNeonSamurai/Artemis/releases
DefaultDirName={autopf}\Artemis
DefaultGroupName=Artemis
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=Artemis-Setup
SetupIconFile=..\assets\artemis.ico
UninstallDisplayIcon={app}\{#AppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
UsePreviousAppDir=yes
VersionInfoVersion={#AppVersion}
VersionInfoCompany=NeonSamurai
VersionInfoDescription=Artemis Setup
VersionInfoProductName=Artemis

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\artemis.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD-PARTY-LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\MARKDOWN_V3.md"; DestDir: "{app}\docs"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Artemis"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\{#AppExeName}"
Name: "{autodesktop}\Artemis"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,Artemis}"; Flags: nowait postinstall skipifsilent
