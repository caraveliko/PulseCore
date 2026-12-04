; SPDX-License-Identifier: GPL-2.0-or-later
; Script de Inno Setup para el instalador de Videodrome (Windows x64).
; Por defecto instala en modo por usuario (%LOCALAPPDATA%\Programs\Videodrome)
; sin requerir elevación UAC, permitiendo elegir instalación para todo el equipo.

#ifndef AppVersion
  #define AppVersion "0.5.3"
#endif

#ifndef SourceDir
  #define SourceDir "..\..\dist\Videodrome-Server-Windows"
#endif

#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

[Setup]
AppId={{8E3C6B4A-5A9D-4F2E-9D1C-7B2E4F1A8C30}
AppName=Videodrome
AppVersion={#AppVersion}
AppVerName=Videodrome {#AppVersion}
AppPublisher=Videodrome
DefaultDirName={autopf}\Videodrome
DefaultGroupName=Videodrome
AllowNoIcons=yes
LicenseFile=..\..\LICENSE
InfoBeforeFile=DISCLAIMER.txt
OutputDir={#OutputDir}
OutputBaseFilename=Videodrome-Setup-{#AppVersion}-x64
SetupIconFile=..\..\crates\mule-daemon\assets\app_icon.ico
UninstallDisplayIcon={app}\mule-daemon.exe
UninstallDisplayName=Videodrome {#AppVersion}
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
DisableProgramGroupPage=yes

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el Escritorio"; GroupDescription: "Opciones adicionales:"
Name: "autostart"; Description: "Iniciar Videodrome automáticamente al arrancar Windows"; GroupDescription: "Opciones adicionales:"
Name: "addtopath"; Description: "Añadir mule-cli al PATH"; GroupDescription: "Opciones adicionales:"

[Files]
; Empaqueta los binarios y metadatos previamente ensamblados por build_windows_server.ps1
; (sin portable.flag para conservar configuración y base de datos en %LOCALAPPDATA%\eMuleRust).
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Videodrome"; Filename: "{app}\mule-daemon.exe"; IconFilename: "{app}\mule-daemon.exe"
Name: "{group}\Abrir interfaz web (WebUI)"; Filename: "http://127.0.0.1:4660/"
Name: "{group}\Desinstalar Videodrome"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Videodrome"; Filename: "{app}\mule-daemon.exe"; IconFilename: "{app}\mule-daemon.exe"; Tasks: desktopicon

[Registry]
; Arranque automático en HKA (HKCU en modo por usuario, HKLM en modo administrador).
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Videodrome"; ValueData: """{app}\mule-daemon.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\mule-daemon.exe"; Description: "{cm:LaunchProgram,Videodrome}"; Flags: nowait postinstall skipifsilent

[Code]
// Detiene cualquier instancia en ejecución de mule-daemon.exe para liberar bloqueos de archivo.
procedure StopRunningDaemon();
var
  ResultCode: Integer;
begin
  Exec('taskkill.exe', '/IM mule-daemon.exe /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Sleep(500);
end;

function GetEnvironmentRootKey(): Integer;
begin
  if IsAdminInstallMode then
    Result := HKEY_LOCAL_MACHINE
  else
    Result := HKEY_CURRENT_USER;
end;

function GetEnvironmentSubKey(): string;
begin
  if IsAdminInstallMode then
    Result := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
  else
    Result := 'Environment';
end;

// Añade una carpeta al PATH del usuario o del sistema evitando duplicados.
procedure EnvAddPath(PathToAdd: string);
var
  Paths: string;
  RootKey: Integer;
  SubKey: string;
begin
  RootKey := GetEnvironmentRootKey();
  SubKey := GetEnvironmentSubKey();

  if not RegQueryStringValue(RootKey, SubKey, 'Path', Paths) then
    Paths := '';

  if Pos(';' + Uppercase(PathToAdd) + ';', ';' + Uppercase(Paths) + ';') > 0 then
    Exit;

  if (Paths <> '') and (Paths[Length(Paths)] <> ';') then
    Paths := Paths + ';';
  Paths := Paths + PathToAdd;

  RegWriteExpandStringValue(RootKey, SubKey, 'Path', Paths);
end;

// Elimina la carpeta de la aplicación del PATH durante la desinstalación.
procedure EnvRemovePath(PathToRemove: string);
var
  Paths: string;
  RootKey: Integer;
  SubKey: string;
  P: Integer;
begin
  RootKey := GetEnvironmentRootKey();
  SubKey := GetEnvironmentSubKey();

  if not RegQueryStringValue(RootKey, SubKey, 'Path', Paths) then
    Exit;

  P := Pos(';' + Uppercase(PathToRemove) + ';', ';' + Uppercase(Paths) + ';');
  if P = 0 then
    Exit;

  // Normaliza con delimitadores para extraer exactamente el segmento coincidente.
  Paths := ';' + Paths + ';';
  Delete(Paths, P, Length(PathToRemove) + 1);
  if (Length(Paths) > 0) and (Paths[1] = ';') then
    Delete(Paths, 1, 1);
  if (Length(Paths) > 0) and (Paths[Length(Paths)] = ';') then
    Delete(Paths, Length(Paths), 1);

  RegWriteExpandStringValue(RootKey, SubKey, 'Path', Paths);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    StopRunningDaemon()
  else if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    EnvAddPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: string;
begin
  if CurUninstallStep = usUninstall then
  begin
    StopRunningDaemon();
    EnvRemovePath(ExpandConstant('{app}'));
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    DataDir := ExpandConstant('{localappdata}\eMuleRust');
    if DirExists(DataDir) and (not UninstallSilent) then
    begin
      if MsgBox(
        '¿Deseas eliminar también la configuración y la base de datos de Videodrome en "' + DataDir + '"?' + #13#10 +
        '(Selecciona No para conservar tus descargas, biblioteca y ajustes).',
        mbConfirmation, MB_YESNO or MB_DEFBUTTON2
      ) = IDYES then
      begin
        DelTree(DataDir, True, True, True);
      end;
    end;
  end;
end;
