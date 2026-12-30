#ifndef AppVersion
  #error Run build.ps1 -Installer to supply AppVersion and Payload.
#endif

[Setup]
AppId={{8E31487E-04F5-405A-9878-E46359618E96}
AppName=净影 Watermark Studio
AppVersion={#AppVersion}
AppPublisher=Junsun-TOO
AppPublisherURL=https://github.com/Junsun-TOO/watermark-studio
AppSupportURL=https://github.com/Junsun-TOO/watermark-studio/issues
AppUpdatesURL=https://github.com/Junsun-TOO/watermark-studio/releases
VersionInfoVersion={#AppVersion}.0
DefaultDirName={localappdata}\Programs\Watermark Studio
DefaultGroupName=Watermark Studio
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
DisableDirPage=no
AllowNoIcons=yes
WizardStyle=modern
SetupIconFile=..\icons\icon.ico
UninstallDisplayIcon={app}\净影.exe
OutputDir=..\dist
OutputBaseFilename=Watermark-Studio-v{#AppVersion}-Windows-x64-Setup
Compression=lzma2/fast
SolidCompression=yes
CloseApplications=no
RestartApplications=no
ShowLanguageDialog=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "zh"; MessagesFile: "compiler:Default.isl,Chinese.isl"

[CustomMessages]
zh.Desktop=创建桌面快捷方式
en.Desktop=Create a desktop shortcut
zh.StartApp=启动净影
en.StartApp=Launch Watermark Studio
zh.Shortcut=净影
en.Shortcut=Watermark Studio

[Messages]
zh.SelectTasksLabel2=请选择快捷方式。运行净影需要 Microsoft Edge WebView2 运行时。
en.SelectTasksLabel2=Choose shortcuts. Watermark Studio requires the Microsoft Edge WebView2 Runtime.

[Tasks]
Name: "desktop"; Description: "{cm:Desktop}"; Flags: unchecked

[Files]
Source: "{#Payload}\净影.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\ffmpeg.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\ffprobe.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\FFmpeg-LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\FFmpeg-NOTICE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\README.en.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\examples\motion-demo.mp4"; DestDir: "{app}\examples"; Flags: ignoreversion
Source: "{#Payload}\examples\motion-demo.wmstudio"; DestDir: "{app}\examples"; Flags: ignoreversion
Source: "{#Payload}\docs\images\*.png"; DestDir: "{app}\docs\images"; Flags: ignoreversion

[Icons]
Name: "{group}\{cm:Shortcut}"; Filename: "{app}\净影.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\{cm:Shortcut}"; Filename: "{app}\净影.exe"; WorkingDir: "{app}"; Tasks: desktop

[Run]
Filename: "{app}\净影.exe"; Description: "{cm:StartApp}"; WorkingDir: "{app}"; Flags: postinstall nowait skipifsilent
