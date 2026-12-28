; The installer for Windows, for the user who runs it: it needs no
; administrator, so that kubers can bring itself up to date.
; packaging/windows/package.ps1 builds it.

#if Arch == "arm64"
  #define Allowed "arm64"
#else
  #define Allowed "x64compatible"
#endif

[Setup]
AppId={{3802B09E-C45F-4BFE-BE0A-39591DDA75A3}
AppName=kubers
AppVersion={#Version}
AppPublisher=kubers
AppPublisherURL=https://github.com/kubersmc/project-kubers
AppSupportURL=https://github.com/kubersmc/project-kubers/issues
AppUpdatesURL=https://github.com/kubersmc/project-kubers/releases
DefaultDirName={localappdata}\Programs\kubers
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed={#Allowed}
ArchitecturesInstallIn64BitMode={#Allowed}
LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
OutputBaseFilename=kubers-{#Version}-{#Arch}-setup
SetupIconFile=kubers.ico
UninstallDisplayIcon={app}\kubers.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; A game that is open runs in kubers too, and closing it could lose what was
; played. So the player is asked to close it instead.
CloseApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\target\windows\*"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\setup-kind"; DestDir: "{app}"; DestName: "install-kind"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\kubers"; Filename: "{app}\kubersw.exe"; IconFilename: "{app}\kubers.ico"
Name: "{autodesktop}\kubers"; Filename: "{app}\kubersw.exe"; IconFilename: "{app}\kubers.ico"; Tasks: desktopicon

[Run]
; Also when it runs silently, which is how kubers brings itself up to date.
Filename: "{app}\kubersw.exe"; Description: "{cm:LaunchProgram,kubers}"; Flags: nowait postinstall
