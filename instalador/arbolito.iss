; Instalador del Arbolito navideño (Inno Setup 6)
; Generar todo (compila y crea el instalador):  .\instalador\crear_instalador.ps1
; La versión se toma de Cargo.toml y se pasa como /DMyAppVersion=x.y.z

#define MyAppName "Arbolito navideño"
#ifndef MyAppVersion
  #define MyAppVersion "0.0.0"
#endif
#define MyAppExe "arbolito_navidad.exe"
; AppId FIJO: así cada instalación nueva actualiza la anterior en vez de duplicarla
#define MyAppId "{A027A17C-AD0B-4401-A5D8-901E347ED2B4}"

[Setup]
AppId={{#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppName}
VersionInfoVersion={#MyAppVersion}
VersionInfoProductVersion={#MyAppVersion}
DefaultDirName={autopf}\Arbolito navideño
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
; Al actualizar se reutiliza la misma carpeta y no se vuelve a preguntar
UsePreviousAppDir=yes
DisableDirPage=auto
; Solo por usuario y sin administrador: evita tener una copia "para todos" y otra "para mí"
PrivilegesRequired=lowest
; Si el arbolito está abierto, se cierra solo antes de copiar (ver [Code])
CloseApplications=force
OutputDir=..\dist
OutputBaseFilename=ArbolitoNavideno-Setup-{#MyAppVersion}
SetupIconFile=..\assets\arbolito.ico
UninstallDisplayIcon={app}\{#MyAppExe}
UninstallDisplayName={#MyAppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "escritorio"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Accesos directos:"
Name: "inicio"; Description: "Abrir el arbolito al iniciar Windows"; GroupDescription: "Inicio automático:"; Flags: unchecked

[Files]
Source: "..\target\release\{#MyAppExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExe}"
Name: "{group}\Desinstalar {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExe}"; Tasks: escritorio

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "ArbolitoNavideno"; ValueData: """{app}\{#MyAppExe}"""; Flags: uninsdeletevalue; Tasks: inicio

[Run]
Filename: "{app}\{#MyAppExe}"; Description: "Abrir el arbolito ahora"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{cmd}"; Parameters: "/C taskkill /IM {#MyAppExe} /F"; Flags: runhidden; RunOnceId: "CerrarArbolito"

[Code]
const
  ClaveDesinstalar = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppId}_is1';

{ Compara versiones "a.b.c": devuelve -1, 0 o 1 }
function CompararVersion(A, B: String): Integer;
var
  i, na, nb, p: Integer;
begin
  Result := 0;
  for i := 1 to 3 do
  begin
    p := Pos('.', A); if p = 0 then p := Length(A) + 1;
    na := StrToIntDef(Copy(A, 1, p - 1), 0); Delete(A, 1, p);
    p := Pos('.', B); if p = 0 then p := Length(B) + 1;
    nb := StrToIntDef(Copy(B, 1, p - 1), 0); Delete(B, 1, p);
    if na > nb then begin Result := 1; Exit; end;
    if na < nb then begin Result := -1; Exit; end;
  end;
end;

procedure CerrarArbolito();
var
  Codigo: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM {#MyAppExe} /F', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
end;

function InitializeSetup(): Boolean;
var
  Instalada, Desinstalador: String;
  Codigo: Integer;
begin
  Result := True;

  { Instalación antigua "para todos los usuarios" (v1.0.0): se quita para no tener dos copias }
  if (not RegQueryStringValue(HKCU, ClaveDesinstalar, 'DisplayVersion', Instalada)) and
     RegQueryStringValue(HKLM64, ClaveDesinstalar, 'UninstallString', Desinstalador) then
  begin
    if SuppressibleMsgBox('Hay una versión anterior instalada para todos los usuarios.' + #13#10 +
       'Se desinstalará primero para no tener el arbolito duplicado.', mbInformation, MB_OKCANCEL, IDOK) = IDCANCEL then
    begin
      Result := False;
      Exit;
    end;
    CerrarArbolito();
    ShellExec('', RemoveQuotes(Desinstalador), '/SILENT', '', SW_SHOW, ewWaitUntilTerminated, Codigo);
  end;

  { Misma instalación (por usuario): comparar versiones }
  if RegQueryStringValue(HKCU, ClaveDesinstalar, 'DisplayVersion', Instalada) then
  begin
    case CompararVersion(Instalada, '{#MyAppVersion}') of
      1:
        begin
          SuppressibleMsgBox('Ya tienes instalada una versión más nueva (' + Instalada + ').' + #13#10 +
            'No se instalará la versión {#MyAppVersion}.', mbInformation, MB_OK, IDOK);
          Result := False;
        end;
      0:
        Result := SuppressibleMsgBox('La versión ' + Instalada + ' ya está instalada.' + #13#10 +
          '¿Quieres reinstalarla?', mbConfirmation, MB_YESNO, IDYES) = IDYES;
    end;
  end;

  if Result then
    CerrarArbolito();
end;
