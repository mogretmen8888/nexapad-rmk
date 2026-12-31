[Setup]
AppId={{7B0F4C3E-5A8D-4E2B-9C61-4E584D524D4B}
AppName=Nexapad RMK
AppVersion=1.18.2
DefaultDirName={localappdata}\Programs\Nexapad RMK
DefaultGroupName=Nexapad RMK
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
OutputDir=Cikti
OutputBaseFilename=NexapadRMK-Kurulum-1.18.2
SetupIconFile=nexapad.ico
UninstallDisplayIcon={app}\nexapad-rmk.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "desktopicon"; Description: "Masaüstüne kısayol oluştur"

[InstallDelete]
; eski surumlerle gelen ornek pluginler
Type: filesandordirs; Name: "{app}\plugins\ornek"
Type: filesandordirs; Name: "{app}\plugins\stop_kombo"

[Files]
Source: "nexapad-rmk.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "nexapad-rmk-firmware-1.6.0.uf2"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Nexapad RMK"; Filename: "{app}\nexapad-rmk.exe"
Name: "{userdesktop}\Nexapad RMK"; Filename: "{app}\nexapad-rmk.exe"; Tasks: desktopicon

[Registry]
; "Windows ile baslat" kaydi kaldirirken silinsin
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "NexapadRMK"; ValueType: none; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\nexapad-rmk.exe"; Description: "Nexapad RMK'yi aç"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM nexapad-rmk.exe"; Flags: runhidden; RunOnceId: "kapat"

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var Kod: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM nexapad-rmk.exe', '', SW_HIDE, ewWaitUntilTerminated, Kod);
  Result := '';
end;
