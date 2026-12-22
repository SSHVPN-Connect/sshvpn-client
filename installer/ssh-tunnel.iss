#ifndef AppVersion
  #error AppVersion must be provided
#endif
#ifndef PayloadDir
  #error PayloadDir must be provided
#endif

[Setup]
AppId={{A86E5573-6188-483F-8F5F-D647F155DDE9}
AppName=SSH Tunnel
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}
AppPublisher=SSH Tunnel
AppPublisherURL=https://github.com/SSHVPN-Connect/sshvpn-client
DefaultDirName={autopf}\SSH Tunnel
DisableDirPage=yes
DisableProgramGroupPage=yes
UsePreviousAppDir=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
UninstallDisplayIcon={app}\ssh-tunnel.exe
SetupIconFile=..\assets\ssh-tunnel.ico
ChangesAssociations=yes
OutputDir=..\target\release
OutputBaseFilename=ssh-tunnel-setup-x64
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
CloseApplicationsFilter=ssh-tunnel.exe,ssh-tunnel-awg.exe,wintun.dll,sing-box.exe,xray.exe,openflux.exe,libcronet.dll
RestartApplications=no
WizardStyle=modern
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage
UsePreviousLanguage=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
english.StopClientError=Could not close SSH Tunnel. Exit it from the system tray and retry.
russian.StopClientError=Не удалось закрыть SSH Tunnel. Выйдите из приложения через значок в трее и повторите установку.

[Files]
Source: "stop-client.ps1"; Flags: dontcopy
#if FileExists("..\target\extras\zap.zip")
Source: "..\target\extras\zap.zip"; DestDir: "{app}"; DestName: "flowseal-2.0.0.zip"; Flags: ignoreversion
#endif
Source: "tools-zapret.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\diagnostics\*"; DestDir: "{app}\diagnostics"; Flags: ignoreversion
Source: "network-service.ps1"; Flags: dontcopy
Source: "network-service.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\ssh-tunnel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\ssh-tunnel-awg.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\AWG-LICENSES.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#PayloadDir}\wintun.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\WINTUN-LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\openflux.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\OPENFLUX-*.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "openflux-source.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#PayloadDir}\xray.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\XRAY-LICENSE.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#PayloadDir}\sing-box.exe"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#PayloadDir}\libcronet.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#PayloadDir}\SING-BOX-LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "sing-box-source.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\Twemoji-LICENSE.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\assets\lucide\LICENSE"; DestDir: "{app}\licenses"; DestName: "Lucide-LICENSE.txt"; Flags: ignoreversion
Source: "..\assets\fonts\Inter-OFL.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\assets\fonts\IBMPlexMono-OFL.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{commonprograms}\22 SSH Tunnel"; Filename: "{app}\ssh-tunnel.exe"; WorkingDir: "{app}"; IconFilename: "{app}\ssh-tunnel.exe"; AppUserModelID: "SSHVPNConnect.SSHTunnel"
Name: "{commondesktop}\SSH Tunnel"; Filename: "{app}\ssh-tunnel.exe"; WorkingDir: "{app}"; IconFilename: "{app}\ssh-tunnel.exe"; AppUserModelID: "SSHVPNConnect.SSHTunnel"

[Run]
Filename: "{app}\ssh-tunnel.exe"; Description: "{cm:LaunchProgram,SSH Tunnel}"; Flags: nowait postinstall skipifsilent runasoriginaluser
Filename: "{app}\ssh-tunnel.exe"; Flags: nowait runasoriginaluser; Check: RestartFromUpdate

[InstallDelete]
Type: files; Name: "{commonprograms}\SSH Tunnel.lnk"
Type: files; Name: "{app}\media-check\manifest.json"
Type: files; Name: "{app}\media-check\voice.js"
Type: files; Name: "{app}\media-check\worker.js"
Type: files; Name: "{app}\media-check\bridge.js"
Type: dirifempty; Name: "{app}\media-check"

[UninstallDelete]
Type: filesandordirs; Name: "{app}\Flowseal"
Type: files; Name: "{app}\pending-update.exe"
Type: files; Name: "{app}\vpn-service-startup.log"
Type: files; Name: "{app}\vpn-service-timing.log"
Type: files; Name: "{app}\vpn-service-timing.previous.log"

[Code]
var
  NetworkError: String;

function NetworkService(const Action, ScriptPath: String): Boolean;
var
  Status: Integer;
  ErrorPath: String;
  Details: AnsiString;
begin
  NetworkError := '';
  ErrorPath := ExpandConstant('{tmp}\ssh-tunnel-network-error.txt');
  DeleteFile(ErrorPath);
  Status := 0;
  Result := Exec(
    ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' + ScriptPath +
      '" -Action ' + Action + ' -InstallDir "' + ExpandConstant('{app}') +
      '" -ErrorFile "' + ErrorPath + '"',
    ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, Status) and (Status = 0);
  if not Result then
  begin
    if LoadStringFromFile(ErrorPath, Details) then
      NetworkError := #13#10 + Trim(Utf8Decode(Details))
    else
      NetworkError := #13#10 + 'Exit code: ' + IntToStr(Status);
    if (Action = 'Install') and
       LoadStringFromFile(ExpandConstant('{app}\vpn-service-startup.log'), Details) then
      NetworkError := NetworkError + #13#10 + Trim(Utf8Decode(Details));
    Log('SSH Tunnel Network ' + Action + NetworkError);
  end;
end;

function StopClient(const Options: String): Boolean;
var
  Status: Integer;
begin
  Status := -1;
  Result := Exec(
    ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    ExpandConstant('-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "{tmp}\stop-client.ps1" -InstallDir "{app}"') + Options,
    ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, Status) and (Status = 0);
  if not Result then
    Log('SSH Tunnel shutdown failed' + Options + ' exit code ' + IntToStr(Status));
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{autopf}\SSH Tunnel')) <> 0 then
  begin
    Result := 'SSH Tunnel Network requires the default Program Files installation directory.';
    Exit;
  end;
  if not FileExists(ExpandConstant('{app}\ssh-tunnel.exe')) then
    Exit;
  ExtractTemporaryFile('stop-client.ps1');
  if not StopClient('') then
  begin
    Result := ExpandConstant('{cm:StopClientError}');
    Exit;
  end;
  ExtractTemporaryFile('network-service.ps1');
  if not NetworkService('Stop', ExpandConstant('{tmp}\network-service.ps1')) then
    Result := 'Could not stop the SSH Tunnel Network service.' + NetworkError
  else if not StopClient(' -AfterServiceStop') then
  begin
    Result := ExpandConstant('{cm:StopClientError}');
    NetworkService('Install', ExpandConstant('{tmp}\network-service.ps1'));
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and
     not NetworkService('Install', ExpandConstant('{app}\network-service.ps1')) then
    RaiseException('Could not start the SSH Tunnel Network service.' + NetworkError);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Code: Integer;
begin
  if (CurUninstallStep = usUninstall) and DirExists(ExpandConstant('{app}\Flowseal')) then
  begin
    if not Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
      ExpandConstant('-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "{app}\tools-zapret.ps1" -Action Remove'),
      ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, Code) or (Code <> 0) then
      RaiseException('Could not remove SSH Tunnel Zapret.');
  end;
  if (CurUninstallStep = usUninstall) and
     not NetworkService('Uninstall', ExpandConstant('{app}\network-service.ps1')) then
    RaiseException('Could not remove the SSH Tunnel Network service.' + NetworkError);
end;

function RestartFromUpdate: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:RESTARTAPP|0}') = '1');
end;
