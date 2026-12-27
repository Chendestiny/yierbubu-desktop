#define AppName "一二布布桌宠"
#define AppVersion "0.3.0"
#define AppPublisher "Chendestiny"
#define AppURL "https://github.com/Chendestiny/yierbubu-desktop"
#define AppExeName "yierbubu-desktop.exe"
#define RootDir "..\.."

[Setup]
AppId={{B4E3D4B2-8F1C-4A6E-9D2E-7C3A5B6D8E90}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}/releases
VersionInfoVersion={#AppVersion}.0
VersionInfoProductName={#AppName}
VersionInfoProductVersion={#AppVersion}
VersionInfoDescription={#AppName} 安装程序
DefaultDirName={userpf}\YiErBuBuDesktop
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
AllowNoIcons=yes
OutputDir={#RootDir}\output
OutputBaseFilename=yierbubu-desktop-setup-v{#AppVersion}
SetupIconFile={#RootDir}\build\icon.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\build\icon.ico
SetupLogging=yes

[Languages]
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "创建桌面快捷方式"; GroupDescription: "附加任务："; Flags: checkedonce
Name: "autostart"; Description: "开机自动启动桌宠（之后可在右键菜单或托盘菜单中关闭）"; GroupDescription: "附加任务："; Flags: unchecked

[Files]
Source: "{#RootDir}\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RootDir}\asset\meme-picked\*"; DestDir: "{app}\asset\meme-picked"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#RootDir}\build\icon.ico"; DestDir: "{app}\build"; Flags: ignoreversion
Source: "{#RootDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\build\icon.ico"
Name: "{group}\卸载 {#AppName}"; Filename: "{uninstallexe}"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\build\icon.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "YiErBuBuDesktopPet"; ValueData: """{app}\{#AppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#AppExeName}"; Description: "运行 {#AppName}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'YiErBuBuDesktopPet');
end;