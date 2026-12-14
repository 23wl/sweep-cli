#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId=23wl.sweep-cli
AppName=Sweep
SetupIconFile=sweep.ico
AppVersion={#AppVersion}
AppPublisher=23wl
AppPublisherURL=https://github.com/23wl/sweep-cli
DefaultDirName={autopf}\sweep-cli
DisableDirPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesEnvironment=yes
UninstallDisplayIcon={app}\sweep.exe
OutputDir=..\dist
OutputBaseFilename=sweep-setup
WizardStyle=modern

[Files]
Source: "..\target\release\sweep.exe"; DestDir: "{app}"; Flags: ignoreversion

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Icons]
Name: "{autoprograms}\Sweep"; Filename: "{app}\sweep.exe"
Name: "{autodesktop}\Sweep"; Filename: "{app}\sweep.exe"; Tasks: desktopicon

[InstallDelete]
Type: files; Name: "{autoprograms}\Sweep CLI.lnk"
Type: files; Name: "{autodesktop}\Sweep CLI.lnk"

[Code]
const
  StateKey = 'Software\23wl\sweep-cli';

procedure UpdatePath(Installing: Boolean);
var
  Key, Dir, Value, Entry, Owned: String;
  First, Last: Integer;
begin
  if IsAdminInstallMode then
    Key := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
  else
    Key := 'Environment';
  Dir := ExpandConstant('{app}');
  { Leave entries that predate installation alone, even after upgrades. }
  if not Installing then begin
    if not RegQueryStringValue(HKA, StateKey, 'AddedPath', Owned) or
       (CompareText(Owned, Dir) <> 0) then Exit;
  end;
  Value := '';
  if RegValueExists(HKA, Key, 'Path') and
     not RegQueryStringValue(HKA, Key, 'Path', Value) then
    RaiseException('Cannot read PATH.');

  First := 1;
  while First <= Length(Value) do begin
    Last := First;
    while (Last <= Length(Value)) and (Value[Last] <> ';') do
      Last := Last + 1;
    Entry := RemoveBackslashUnlessRoot(RemoveQuotes(Trim(Copy(Value, First, Last - First))));
    if CompareText(Entry, Dir) = 0 then begin
      if Installing then Exit;
      if First > 1 then First := First - 1
      else if Last <= Length(Value) then Last := Last + 1;
      Delete(Value, First, Last - First);
      Break;
    end;
    First := Last + 1;
  end;

  if Installing then begin
    if (Value <> '') and (Value[Length(Value)] <> ';') then Value := Value + ';';
    Value := Value + Dir;
  end;
  if not RegWriteExpandStringValue(HKA, Key, 'Path', Value) then
    RaiseException('Cannot update PATH.');
  if Installing then begin
    if not RegWriteStringValue(HKA, StateKey, 'AddedPath', Dir) then
      RaiseException('Cannot save PATH installation state.');
  end else begin
    RegDeleteValue(HKA, StateKey, 'AddedPath');
    RegDeleteKeyIfEmpty(HKA, StateKey);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then UpdatePath(True);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then UpdatePath(False);
end;
