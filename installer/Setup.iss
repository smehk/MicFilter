#define Exe "MicFilter.exe"
#define AppName GetStringFileInfo("..\builds\publish\MicFilter.exe", "ProductName")
#define Version "2.0.0"
#define ControllerHash GetSHA256OfFile("..\builds\Controller.exe")
[Setup]
AppId=RNNoise4
AppName={#AppName}
AppPublisher=smehk
AppVersion={#Version}
AppVerName={#AppName} {#Version} · Direct
DisableFinishedPage=no
DefaultDirName={localappdata}\Programs\MicFilter
PrivilegesRequired=lowest
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0.18362
SetupIconFile=..\assets\MicFilter.ico
UninstallDisplayIcon={app}\{#Exe}
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=no
WizardStyle=modern dark
WizardSizePercent=150,140
ShowLanguageDialog=yes
OutputDir=..\releases\MicFilter-{#Version}-direct
OutputBaseFilename={#AppName}-Setup
Compression=lzma2/max
SolidCompression=yes
RestartIfNeededByRun=no
CloseApplications=no
[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
[Messages]
fr.ReadyLabel1=L’installation du pilote système demande une autorisation Windows et peut affecter les concentrateurs USB. Windows peut sélectionner MicFilter par défaut. Le pilote reste installé après désinstallation.
en.ReadyLabel1=Installing the system driver requires Windows approval and may affect USB hubs. Windows may select MicFilter by default. Uninstalling MicFilter leaves this driver installed.
es.ReadyLabel1=El controlador requiere autorización y puede afectar a los concentradores USB. Windows puede seleccionar MicFilter por defecto. El controlador permanece al desinstalar MicFilter.
de.ReadyLabel1=Die Installation erfordert eine Windows-Bestätigung und kann USB-Hubs betreffen. Windows kann MicFilter als Standard wählen. Der Treiber bleibt nach der Deinstallation erhalten.
it.ReadyLabel1=Il driver richiede autorizzazione e può influire sugli hub USB. Windows può selezionare MicFilter come predefinito. Il driver resta dopo la disinstallazione.
pt.ReadyLabel1=O driver exige autorização e pode afetar hubs USB. O Windows pode selecionar o MicFilter por padrão. O driver permanece após a desinstalação.
tr.ReadyLabel1=Sürücü için Windows izni gerekir. USB hub’ları etkilenebilir. Windows varsayılan olarak MicFilter’ı seçebilir. Sürücü kaldırma sonrasında kalır.
[CustomMessages]
fr.Updating=Mise à jour en cours…
en.Updating=Updating…
es.Updating=Actualizando…
de.Updating=Aktualisierung läuft…
it.Updating=Aggiornamento in corso…
pt.Updating=Atualizando…
tr.Updating=Güncelleniyor…
fr.Tagline=Ta voix, sans les bruits de fond.
fr.BeginSetup=Installer
fr.Appearance=Choisir l’apparence
fr.Previous=Retour
fr.ContinueSetup=Continuer
en.Tagline=Your voice, without the background noise.
en.BeginSetup=Install
en.Appearance=Choose your appearance
en.Previous=Back
en.ContinueSetup=Continue
de.Tagline=Deine Stimme, ohne Hintergrundgeräusche.
de.BeginSetup=Installieren
de.Appearance=Design auswählen
de.Previous=Zurück
de.ContinueSetup=Weiter
es.Tagline=Tu voz, sin ruido de fondo.
es.BeginSetup=Instalar
es.Appearance=Elige la apariencia
es.Previous=Atrás
es.ContinueSetup=Continuar
it.Tagline=La tua voce, senza rumori di fondo.
it.BeginSetup=Installa
it.Appearance=Scegli il tema
it.Previous=Indietro
it.ContinueSetup=Continua
pt.Tagline=Sua voz, sem ruído de fundo.
pt.BeginSetup=Instalar
pt.Appearance=Escolha a aparência
pt.Previous=Voltar
pt.ContinueSetup=Continuar
tr.Tagline=Arka plan gürültüsü olmadan sesin.
tr.BeginSetup=Yükle
tr.Appearance=Görünümü seç
tr.Previous=Geri
tr.ContinueSetup=Devam et
fr.Change=Modifier l’apparence
fr.Repair=Réparer
fr.Apply=Appliquer
fr.Prepare=Préparation
fr.Installing=Installation
fr.DriverOK=Pilote USB vérifié
fr.DriverMissing=Pilote USB inclus
fr.DriverError=Installation du pilote USB impossible. Aucun pilote existant ne sera remplacé. Vérifie les autorisations et la compatibilité de usbip-win2.
fr.DriverRestart=Redémarre Windows avant de lancer MicFilter. Aucun redémarrage automatique.
fr.FinishNow=Fermer
fr.Files=Fichiers de l’application
fr.Filter=Filtre audio
fr.Sources=Sources et licences
fr.Saved=Apparence enregistrée
fr.QuitFirst=Quitte MicFilter dans la zone de notification avant de continuer.
fr.Update=Mise à jour
fr.Open=Ouvrir MicFilter
fr.Ready=MicFilter est prêt
fr.Usage=Choisis MicFilter comme microphone dans tes applications vocales.
en.Change=Change appearance
en.Repair=Repair
en.Apply=Apply
en.Prepare=Preparation
en.Installing=Installation
en.DriverOK=USB driver detected
en.DriverMissing=USB driver included
en.DriverError=USB driver setup failed. Existing drivers will not be replaced. Check permissions and usbip-win2 compatibility.
en.DriverRestart=Restart Windows before starting MicFilter. No automatic restart.
en.FinishNow=Close
en.Files=Application files
en.Filter=Audio filter
en.Sources=Sources and licenses
en.Saved=Appearance saved
en.QuitFirst=Quit MicFilter from the notification area before continuing.
en.Update=Update
en.Open=Open MicFilter
en.Ready=MicFilter is ready
en.Usage=Choose MicFilter as your microphone in voice apps.
de.Change=Design ändern
de.Repair=Reparieren
de.Apply=Anwenden
de.Prepare=Vorbereitung
de.Installing=Installation
de.DriverOK=USB-Treiber erkannt
de.DriverMissing=USB-Treiber enthalten
de.DriverError=USB-Treiber nicht installiert. Vorhandene Treiber werden nicht ersetzt. Rechte und usbip-win2 prüfen.
de.DriverRestart=Starte Windows vor MicFilter neu. Kein automatischer Neustart.
de.FinishNow=Schließen
de.Files=Anwendungsdateien
de.Filter=Audiofilter
de.Sources=Quellen und Lizenzen
de.Saved=Design gespeichert
de.QuitFirst=Beende MicFilter im Infobereich, bevor du fortfährst.
de.Update=Aktualisieren
de.Open=MicFilter öffnen
de.Ready=MicFilter ist bereit
de.Usage=Wähle MicFilter in deinen Sprach-Apps als Mikrofon aus.
es.Change=Cambiar apariencia
es.Repair=Reparar
es.Apply=Aplicar
es.Prepare=Preparación
es.Installing=Instalación
es.DriverOK=Controlador USB detectado
es.DriverMissing=Controlador USB incluido
es.DriverError=Error del controlador USB. No se reemplazarán controladores existentes. Comprueba los permisos y usbip-win2.
es.DriverRestart=Reinicia Windows antes de abrir MicFilter. No se reiniciará automáticamente.
es.FinishNow=Cerrar
es.Files=Archivos de la aplicación
es.Filter=Filtro de audio
es.Sources=Fuentes y licencias
es.Saved=Apariencia guardada
es.QuitFirst=Cierra MicFilter desde el área de notificación antes de continuar.
es.Update=Actualizar
es.Open=Abrir MicFilter
es.Ready=MicFilter está listo
es.Usage=Elige MicFilter como micrófono en tus aplicaciones de voz.
it.Change=Cambia tema
it.Repair=Ripara
it.Apply=Applica
it.Prepare=Preparazione
it.Installing=Installazione
it.DriverOK=Driver USB rilevato
it.DriverMissing=Driver USB incluso
it.DriverError=Installazione del driver USB non riuscita. I driver esistenti non saranno sostituiti. Verifica i permessi e usbip-win2.
it.DriverRestart=Riavvia Windows prima di aprire MicFilter. Nessun riavvio automatico.
it.FinishNow=Chiudi
it.Files=File dell’applicazione
it.Filter=Filtro audio
it.Sources=Sorgenti e licenze
it.Saved=Tema salvato
it.QuitFirst=Chiudi MicFilter dall’area di notifica prima di continuare.
it.Update=Aggiorna
it.Open=Apri MicFilter
it.Ready=MicFilter è pronto
it.Usage=Scegli MicFilter come microfono nelle app vocali.
pt.Change=Alterar aparência
pt.Repair=Reparar
pt.Apply=Aplicar
pt.Prepare=Preparação
pt.Installing=Instalação
pt.DriverOK=Driver USB detectado
pt.DriverMissing=Driver USB incluído
pt.DriverError=Falha na instalação do driver USB. Drivers existentes não serão substituídos. Verifique permissões e usbip-win2.
pt.DriverRestart=Reinicie o Windows antes de abrir o MicFilter. Não haverá reinício automático.
pt.FinishNow=Fechar
pt.Files=Arquivos do aplicativo
pt.Filter=Filtro de áudio
pt.Sources=Fontes e licenças
pt.Saved=Aparência salva
pt.QuitFirst=Feche o MicFilter na área de notificação antes de continuar.
pt.Update=Atualizar
pt.Open=Abrir MicFilter
pt.Ready=MicFilter está pronto
pt.Usage=Selecione o MicFilter como microfone nos aplicativos de voz.
tr.Change=Görünümü değiştir
tr.Repair=Onar
tr.Apply=Uygula
tr.Prepare=Hazırlık
tr.Installing=Kurulum
tr.DriverOK=USB sürücüsü algılandı
tr.DriverMissing=USB sürücüsü dahil
tr.DriverError=USB sürücüsü yüklenemedi. Mevcut sürücüler değiştirilmez. İzinleri ve usbip-win2 uyumluluğunu kontrol edin.
tr.DriverRestart=MicFilter’ı açmadan önce Windows’u yeniden başlat. Otomatik yeniden başlatma yok.
tr.FinishNow=Kapat
tr.Files=Uygulama dosyaları
tr.Filter=Ses filtresi
tr.Sources=Kaynaklar ve lisanslar
tr.Saved=Görünüm kaydedildi
tr.QuitFirst=Devam etmeden önce MicFilter’ı bildirim alanından kapat.
tr.Update=Güncelle
tr.Open=MicFilter’ı aç
tr.Ready=MicFilter hazır
tr.Usage=Sesli uygulamalarında mikrofon olarak MicFilter’ı seç.
fr.PackageCheck=Vérification du pilote inclus
fr.DeviceCheck=Détection du pilote USB
fr.DeviceInstall=Installation du pilote du micro virtuel
fr.AppFiles=Installation de MicFilter et du filtre audio
fr.Shortcuts=Raccourci et préférences de démarrage
fr.Pending=En attente
fr.Active=En cours
fr.Complete=Terminé
fr.Present=Déjà présent
fr.RestartNeeded=Redémarrage requis
en.PackageCheck=Verify bundled driver
en.DeviceCheck=Check USB driver
en.DeviceInstall=Install virtual microphone driver
en.AppFiles=Install MicFilter and audio filter
en.Shortcuts=Shortcut and startup preferences
en.Pending=Pending
en.Active=In progress
en.Complete=Done
en.Present=Already installed
en.RestartNeeded=Restart required
de.PackageCheck=Treiberpaket prüfen
de.DeviceCheck=USB-Treiber erkennen
de.DeviceInstall=Virtuellen Mikrofontreiber installieren
de.AppFiles=MicFilter und Audiofilter installieren
de.Shortcuts=Verknüpfung und Autostart-Einstellungen
de.Pending=Ausstehend
de.Active=Läuft
de.Complete=Fertig
de.Present=Bereits installiert
de.RestartNeeded=Neustart nötig
es.PackageCheck=Verificar el controlador incluido
es.DeviceCheck=Detectar el controlador USB
es.DeviceInstall=Instalar el controlador del micrófono virtual
es.AppFiles=Instalar MicFilter y el filtro de audio
es.Shortcuts=Acceso directo y preferencias de inicio
es.Pending=Pendiente
es.Active=En curso
es.Complete=Listo
es.Present=Ya instalado
es.RestartNeeded=Reinicio necesario
it.PackageCheck=Verifica del driver incluso
it.DeviceCheck=Controllo driver USB
it.DeviceInstall=Installazione driver microfono virtuale
it.AppFiles=Installazione di MicFilter e del filtro audio
it.Shortcuts=Collegamento e preferenze di avvio
it.Pending=In attesa
it.Active=In corso
it.Complete=Completato
it.Present=Già presente
it.RestartNeeded=Riavvio richiesto
pt.PackageCheck=Verificar o driver incluído
pt.DeviceCheck=Detetar o driver USB
pt.DeviceInstall=Instalar o driver do microfone virtual
pt.AppFiles=Instalar o MicFilter e o filtro de áudio
pt.Shortcuts=Atalho e preferências de arranque
pt.Pending=Pendente
pt.Active=Em curso
pt.Complete=Concluído
pt.Present=Já instalado
pt.RestartNeeded=Reinício necessário
tr.PackageCheck=Paket sürücüsünü doğrulama
tr.DeviceCheck=USB sürücüsünü algılama
tr.DeviceInstall=Sanal mikrofon sürücüsünü kurma
tr.AppFiles=MicFilter ve ses filtresini kurma
tr.Shortcuts=Kısayol ve başlangıç tercihleri
tr.Pending=Bekliyor
tr.Active=Sürüyor
tr.Complete=Tamamlandı
tr.Present=Zaten yüklü
tr.RestartNeeded=Yeniden başlatın
[InstallDelete]
#include "DotNetLeftovers.iss"

[Files]
Source: "..\builds\Controller.exe"; Flags: dontcopy noencryption
Source: "hero.bmp"; Flags: dontcopy
Source: "logo.bmp"; Flags: dontcopy
Source: "..\builds\skin-default.bmp"; Flags: dontcopy
Source: "..\builds\skin-en.bmp"; Flags: dontcopy
Source: "..\builds\skin-es.bmp"; Flags: dontcopy
Source: "..\builds\skin-de.bmp"; Flags: dontcopy
Source: "..\builds\skin-it.bmp"; Flags: dontcopy
Source: "..\builds\skin-pt.bmp"; Flags: dontcopy
Source: "..\builds\skin-tr.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-rose.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-lame.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-en.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-de.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-es.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-it.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-pt.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-tr.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-rose-en.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-rose-de.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-rose-es.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-rose-it.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-rose-pt.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-rose-tr.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-lame-en.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-lame-de.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-lame-es.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-lame-it.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-lame-pt.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-lame-tr.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-dechue.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-dechue-en.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-dechue-de.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-dechue-es.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-dechue-it.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-dechue-pt.bmp"; Flags: dontcopy
Source: "..\builds\skin-vesper-dechue-tr.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-lame.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-lame-en.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-lame-de.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-lame-es.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-lame-it.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-lame-pt.bmp"; Flags: dontcopy
Source: "..\builds\skin-seraphine-lame-tr.bmp"; Flags: dontcopy
Source: "..\builds\publish\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs; BeforeInstall: StartFiles
Source: "..\builds\AppSource.zip"; DestDir: "{app}\Sources"; Flags: ignoreversion; BeforeInstall: StartSources
Source: "..\dependencies\PluginSource.zip"; DestDir: "{app}\Sources"; Flags: ignoreversion
Source: "..\dependencies\*.txt"; DestDir: "{app}\Sources"; Flags: ignoreversion
Source: "..\docs\Licences-Rust.md"; DestDir: "{app}\Sources"; Flags: ignoreversion
Source: "..\docs\Licences.md"; DestDir: "{app}\Sources"; Flags: ignoreversion
Source: "{localappdata}\RNNoise4\niveau.txt"; DestDir: "{localappdata}\Hushfin"; Flags: external skipifsourcedoesntexist onlyifdoesntexist uninsneveruninstall
Source: "{localappdata}\RNNoise4\niveau.mic"; DestDir: "{localappdata}\Hushfin"; Flags: external skipifsourcedoesntexist onlyifdoesntexist uninsneveruninstall
Source: "{localappdata}\RNNoise4\niveau.position"; DestDir: "{localappdata}\Hushfin"; Flags: external skipifsourcedoesntexist onlyifdoesntexist uninsneveruninstall
Source: "{localappdata}\RNNoise4\niveau.startup"; DestDir: "{localappdata}\Hushfin"; Flags: external skipifsourcedoesntexist onlyifdoesntexist uninsneveruninstall
[Icons]
Name: "{userprograms}\{#AppName}"; Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; BeforeInstall: StartShortcut
[Registry]
; Keep language and skin on uninstall, like the user's microphone preferences.
Root: HKCU; Subkey: "Software\MicFilter"; ValueType: string; ValueName: "Language"; ValueData: "{language}"; Check: SaveLanguage
Root: HKCU; Subkey: "Software\MicFilter"; ValueType: string; ValueName: "Skin"; ValueData: "{code:SelectedSkin}"; Check: SaveSkin
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Hushfin"; ValueData: """{app}\{#Exe}"" --tray"; Check: StartupEnabled
[Run]
Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent; Check: CanLaunch
Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; Flags: nowait skipifnotsilent; Parameters: "--tray"; Check: RestartHidden
Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; Flags: nowait skipifnotsilent; Check: RestartVisible
[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  LegacyKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\RNNoise4';
  SettingsKey = 'Software\MicFilter';
var
  Intro, Appearance: TWizardPage;
  Hero, Gallery, Review, Progress, Finished, Track, Fill: TPanel;
  Sheet, Buffer: TBitmap;
  Picture: TBitmapImage;
  TimerID: UINT_PTR;
  Callback: NativeInt;
  LastFrame, LastX, LastY: Integer;
  Existing, Repairing, Applied, RebootPending: Boolean;
  FinishNote: TNewStaticText;
  LaunchAction: TBitmapButton;
  MaintenanceTitle: String;
  PercentLabel, Detail: TNewStaticText;
  Markers, Steps, States: array[0..5] of TNewStaticText;
  DriverSkipped: Boolean;
  Phase: Integer;
  CancelAction: TBitmapButton;
  InstallAction, ContinueAction: TBitmapButton;
  Choices: array[0..5] of TBitmapButton;
  SkinIds: array[0..5] of String;
  SkinFiles: array[0..5] of String;
  Thumbnails: array[0..5] of TBitmap;
  GalleryBack: TBitmapButton;
  GallerySelection: TNewStaticText;
  GalleryExtra: Integer;
  ReviewSkin: TNewStaticText;
  SkinIndex, InitialSkin: Integer;
  SameVersion: Boolean;
  UpdateCaption: String;
  LastUpdatePercent: Integer;

const
  Graphite = $1F1C1B;
  Ivory = $EAF3F7;
  Gold = $7CC3F6;

function X(N: Integer): Integer;
begin
  Result := WizardForm.ClientWidth * N div 814;
end;

function Y(N: Integer): Integer;
begin
  Result := WizardForm.ClientHeight * N div 518;
end;

function ScreenPanel: TPanel;
begin
  Result := TPanel.Create(WizardForm);
  Result.Visible := False;
  Result.Parent := WizardForm;
  Result.SetBounds(0, 0, WizardForm.ClientWidth, WizardForm.ClientHeight);
  Result.BevelOuter := bvNone;
  Result.ParentBackground := False;
  Result.StyleElements := [];
  Result.Color := Graphite;
end;

function LabelText(Host: TPanel; S: String; L, T, W, H, Size: Integer; Center, Bold: Boolean): TNewStaticText;
var LabelControl: TNewStaticText;
begin
  LabelControl := TNewStaticText.Create(Host);
  LabelControl.Parent := Host;
  LabelControl.StyleElements := [];
  LabelControl.AutoSize := False;
  LabelControl.SetBounds(X(L), Y(T), X(W), Y(H));
  LabelControl.Font.Name := 'Segoe UI';
  if Bold then begin
    LabelControl.Font.Name := 'Century Gothic';
    LabelControl.Font.Style := [fsBold];
  end;
  LabelControl.Font.Height := -X(Size);
  LabelControl.Font.Color := Ivory;
  if Center then LabelControl.Alignment := taCenter;
  LabelControl.WordWrap := True;
  LabelControl.Caption := S;
  Result := LabelControl;
end;

procedure NextPage(Sender: TObject);
begin
  WizardForm.NextButton.OnClick(WizardForm.NextButton);
end;

procedure PreviousPage(Sender: TObject);
begin
  WizardForm.BackButton.OnClick(WizardForm.BackButton);
end;

function ActionButton(Host: TPanel; L, T: Integer; Title: String; ForwardAction: Boolean): TBitmapButton;
var B: TBitmap; W, H: Integer; S: String;
begin
  Result := TBitmapButton.Create(Host);
  Result.Parent := Host;
  Result.Caption := Title;
  Result.Cursor := crHand;
  Result.BackColor := Graphite;
  W := X(198);
  H := Y(46);
  Result.SetBounds(X(L), Y(T), W+4, H+4);
  B := TBitmap.Create;
  try
    B.Width := W;
    B.Height := H;
    B.Canvas.Brush.Color := Graphite;
    B.Canvas.Pen.Color := Graphite; B.Canvas.Rectangle(0,0,W,H);
    B.Canvas.Font.Name := 'Segoe UI Semibold';
    B.Canvas.Font.Height := -X(16);
    if ForwardAction then begin
      B.Canvas.Brush.Color := Ivory;
      B.Canvas.Pen.Color := Ivory;
      B.Canvas.RoundRect(0,0,W,H,X(21),X(21));
      B.Canvas.Font.Color := Graphite;
      Result.OnClick := @NextPage;
      S := Title + '    →';
    end else begin
      B.Canvas.Font.Color := Ivory;
      Result.OnClick := @PreviousPage;
      if Host = Progress then begin
        B.Canvas.Pen.Color := $585655;
        B.Canvas.RoundRect(1,1,W-1,H-1,X(18),X(18));
        S := Title; StringChangeEx(S, '&', '', True);
      end else S := '←   ' + Title;
    end;
    B.Canvas.TextOut((W-B.Canvas.TextWidth(S)) div 2, (H-B.Canvas.TextHeight(S)) div 2, S);
    Result.Bitmap := B;
  finally
    B.Free;
  end;
end;

type
  TGalleryMonitor = record
    Size: LongWord;
    Bounds, Work: TRect;
    Flags: LongWord;
  end;

function MonitorFromWindow(Window: HWND; Flags: LongWord): NativeInt;
external 'MonitorFromWindow@user32.dll stdcall';
function GetMonitorInfo(Monitor: NativeInt; var Info: TGalleryMonitor): Boolean;
external 'GetMonitorInfoW@user32.dll stdcall';
function SetStretchBltMode(DC: NativeInt; Mode: Integer): Integer;
external 'SetStretchBltMode@gdi32.dll stdcall';
function StretchBlt(DC: NativeInt; Left, Top, Width, Height: Integer;
  Src: NativeInt; SX, SY, SW, SH: Integer; Op: LongWord): Boolean;
external 'StretchBlt@gdi32.dll stdcall';

procedure DrawChoice(I: Integer);
var Card, Photo: TBitmap; W,H,Foot,PH,PW,R,CX,CY: Integer;
begin
  Card := TBitmap.Create;
  try
    Photo := Thumbnails[I];
    W := Choices[I].Width-4; H := Choices[I].Height-4;
    Card.Width := W; Card.Height := H;
    Foot := X(28);
    Card.Canvas.Brush.Color := Graphite;
    Card.Canvas.Pen.Color := Graphite;
    Card.Canvas.Rectangle(0,0,W,H);
    if (I = 1) or (I = 5) then Card.Canvas.Brush.Color := $DDD1E6
    else Card.Canvas.Brush.Color := $201F1D;
    if I = SkinIndex then begin
      Card.Canvas.Pen.Color := Gold;
      Card.Canvas.Pen.Width := X(2)+1;
    end else Card.Canvas.Pen.Color := $464241;
    Card.Canvas.RoundRect(2,2,W-2,H-2,X(20),X(20));
    PH := H-Foot-X(12);
    PW := PH*Photo.Width div Photo.Height;
    if PW > W-X(22) then begin
      PW := W-X(22);
      PH := PW*Photo.Height div Photo.Width;
    end;
    SetStretchBltMode(Card.Canvas.Handle,4);
    StretchBlt(Card.Canvas.Handle,(W-PW) div 2,(H-Foot-PH) div 2,PW,PH,
      Photo.Canvas.Handle,0,0,Photo.Width,Photo.Height,$CC0020);
    if I = SkinIndex then Card.Canvas.Brush.Color := $282D32
    else Card.Canvas.Brush.Color := $282625;
    Card.Canvas.Pen.Color := Card.Canvas.Brush.Color;
    Card.Canvas.Pen.Width := 1;
    Card.Canvas.RoundRect(4,H-Foot,W-4,H-4,X(14),X(14));
    Card.Canvas.Rectangle(4,H-Foot,W-4,H-Foot div 2);
    Card.Canvas.Font.Name := 'Segoe UI Semibold';
    Card.Canvas.Font.Height := -X(15);
    Card.Canvas.Font.Color := Ivory;
    CY := H-(Foot+4) div 2;
    Card.Canvas.TextOut(X(14),CY-Card.Canvas.TextHeight('Ag') div 2,Choices[I].Caption);
    CX := W-X(20); R := X(8);
    if I = SkinIndex then Card.Canvas.Pen.Color := Gold
    else Card.Canvas.Pen.Color := $969393;
    Card.Canvas.Ellipse(CX-R,CY-R,CX+R,CY+R);
    if I = SkinIndex then begin
      R := X(5);
      Card.Canvas.Brush.Color := Gold;
      Card.Canvas.Ellipse(CX-R,CY-R,CX+R,CY+R);
    end;
    Choices[I].Bitmap := Card;
  finally
    Card.Free;
  end;
end;

procedure ShowSkin(Index: Integer);
var Last: Integer;
begin
  Last := SkinIndex;
  SkinIndex := Index;
  DrawChoice(Last);
  DrawChoice(Index);
  GallerySelection.Caption := Choices[Index].Caption;
end;

procedure ChooseSkin(Sender: TObject);
var I: Integer;
begin
  for I := 0 to 5 do
    if Sender = Choices[I] then ShowSkin(I);
end;

// Keep the footer visible on compact screens and use spare height for previews.
procedure SizeGallery(Opening: Boolean);
var Info: TGalleryMonitor; Extra,NewTop,Room,I,PosIndex,RowHeight: Integer;
begin
  Extra := 0;
  Info.Size := 40;
  NewTop := WizardForm.Top + GalleryExtra div 2;
  if GetMonitorInfo(MonitorFromWindow(WizardForm.Handle,2),Info) then begin
    Room := Info.Work.Bottom-Info.Work.Top-WizardForm.Height+GalleryExtra-X(24);
    if Opening and (Room > 0) then begin
      Extra := X(216);
      if Room < Extra then Extra := Room;
      NewTop := NewTop-Extra div 2;
    end;
    if NewTop + WizardForm.Height - GalleryExtra + Extra > Info.Work.Bottom then
      NewTop := Info.Work.Bottom-WizardForm.Height+GalleryExtra-Extra;
    if NewTop < Info.Work.Top then NewTop := Info.Work.Top;
  end;
  WizardForm.ClientHeight := Hero.Height+Extra;
  WizardForm.Top := NewTop;
  GalleryExtra := Extra;
  if not Opening then Exit;
  Gallery.Height := WizardForm.ClientHeight;
  RowHeight := (Gallery.Height-X(158)) div 3;
  for PosIndex := 0 to 5 do begin
    case PosIndex of
      1: I := 2;
      2: I := 3;
      3: I := 4;
      4: I := 1;
    else I := PosIndex;
    end;
    Choices[I].TabOrder := PosIndex;
    Choices[I].SetBounds(X(20+390*(PosIndex mod 2)),X(90)+(PosIndex div 2)*RowHeight,
      X(384),RowHeight-X(4));
    DrawChoice(I);
  end;
  ContinueAction.Top := Gallery.Height-X(59);
  GalleryBack.Top := ContinueAction.Top;
  GallerySelection.Top := ContinueAction.Top + X(13);
end;


function SelectedSkin(Param: String): String;
begin
  if WizardSilent then Result := 'orbit'
  else Result := SkinIds[SkinIndex];
end;

procedure CancelSetup(Sender: TObject);
begin
  WizardForm.Close;
end;

function SetTimer(hWnd: HWND; ID: UINT_PTR; Delay: UINT; Callback: NativeInt): UINT_PTR;
external 'SetTimer@user32.dll stdcall';
function KillTimer(hWnd: HWND; ID: UINT_PTR): BOOL;
external 'KillTimer@user32.dll stdcall';
function GetCursorPos(var Pt: TPoint): BOOL;
external 'GetCursorPos@user32.dll stdcall';
function ScreenToClient(hWnd: HWND; var Pt: TPoint): BOOL;
external 'ScreenToClient@user32.dll stdcall';
function IsIconic(hWnd: HWND): BOOL;
external 'IsIconic@user32.dll stdcall';
function Blit(Dest: THandle; X,Y,W,H: Integer; Source: THandle; SX,SY: Integer; Mode: Cardinal): BOOL;
external 'BitBlt@gdi32.dll stdcall';

procedure Animate(Window: HWND; Msg: UINT; ID: UINT_PTR; Tick: DWORD);
var Pt: TPoint; DX,DY,Index,EyeX,EyeY: Integer;
begin
  if WizardForm = nil then Exit;
  if not Hero.Visible then Exit;
  if IsIconic(WizardForm.Handle) then Exit;
  if not GetCursorPos(Pt) then Exit;
  if not ScreenToClient(Hero.Handle, Pt) then Exit;
  DX := (Pt.X - Picture.Left) * 456 div Picture.Width - 284;
  DY := (Pt.Y - Picture.Top) * 304 div Picture.Height - 144;
  EyeX := 284 + (DX * 4) div (Round(Abs(DX)) + 55);
  EyeY := 144 + (DY * 2) div (Round(Abs(DY)) + 60);
  Index := (Tick div 100) mod 32;
  if (Index = LastFrame) and (EyeX = LastX) and (EyeY = LastY) then Exit;
  LastFrame := Index; LastX := EyeX; LastY := EyeY;
  Blit(Buffer.Canvas.Handle,0,0,456,304,Sheet.Canvas.Handle,
    (Index mod 4)*456,(Index div 4)*304,$00CC0020);
  Buffer.Canvas.Brush.Color := $171419;
  Buffer.Canvas.Pen.Color := $171419;
  Buffer.Canvas.Ellipse(EyeX-3, EyeY-3, EyeX+3, EyeY+3);
  Picture.Bitmap := Buffer;
  Picture.Invalidate;
end;

procedure StopAnimation;
begin
  if TimerID <> 0 then KillTimer(0,TimerID);
  TimerID := 0;
end;

procedure DeinitializeSetup;
var I: Integer;
begin
  StopAnimation;
  for I := 0 to 5 do
    if Thumbnails[I] <> nil then Thumbnails[I].Free;
  if Sheet <> nil then Sheet.Free;
  if Buffer <> nil then Buffer.Free;
end;

procedure Header(Host: TPanel);
var Badge: TBitmapImage;
begin
  Badge := TBitmapImage.Create(Host);
  Badge.Parent := Host;
  Badge.Bitmap.LoadFromFile(ExpandConstant('{tmp}\logo.bmp'));
  Badge.Stretch := True;
  Badge.SetBounds(X(22),Y(16),X(28),X(28));
  LabelText(Host,'{#AppName}',57,21,310,30,16,False,True);
end;

procedure Maintain(Sender: TObject);
begin
  Repairing := True;
  if SkinIndex <> InitialSkin then ShowSkin(InitialSkin);
  NextPage(Sender);
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := False;
  if not WizardSilent then Result := Repairing and (PageID = Appearance.ID);
end;

procedure ApplyOnly(Sender: TObject);
begin
  if RegWriteStringValue(HKCU,SettingsKey,'Skin',SelectedSkin('')) then begin
    Applied := True;
    MsgBox(CustomMessage('Saved'),mbInformation,MB_OK);
    WizardForm.Close;
  end else MsgBox(SysErrorMessage(5),mbError,MB_OK);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if WizardSilent then Exit;
  if (CurPageID = Appearance.ID) and SameVersion and not Repairing then begin
    Result := False;
    ApplyOnly(nil);
  end;
end;

procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
begin
  if Applied then begin Cancel := True; Confirm := False; end;
end;

function DriverMatches(Name, Expected: String): Boolean;
var Path, Prefix: String;
begin
  Result := False;
  if not RegQueryStringValue(HKLM,'SYSTEM\CurrentControlSet\Services\'+Name,'ImagePath',Path) then Exit;
  Prefix := '\SystemRoot\';
  if CompareText(Copy(Path,1,Length(Prefix)),Prefix)=0 then
    Path := ExpandConstant('{win}\')+Copy(Path,Length(Prefix)+1,Length(Path));
  if Copy(Path,1,4)='\??\' then Delete(Path,1,4);
  Prefix := ExpandConstant('{win}\System32\');
  if CompareText(Copy(Path,1,Length(Prefix)),Prefix)<>0 then Exit;
  if (Pos('..',Path)>0) or (CompareText(ExtractFileName(Path),Name+'.sys')<>0) then Exit;
  Path := ExpandConstant('{sysnative}\')+Copy(Path,Length(Prefix)+1,Length(Path));
  try
    Result := CompareText(GetSHA256OfFile(Path),Expected)=0;
  except
    Result := False;
  end;
end;

function DriverPresent: Boolean;
begin
  Result := DriverMatches('usbip2_ude','ABD4FC43DCE40E027E4ACC884CBFE92433E026206F6565C5EE5284A39441169A') and
            DriverMatches('usbip2_filter','B93A5FC3C23D56F9B49634742374E32F269E53F764CAA2D5FCB43E3259F7ECED');
end;

function CanLaunch: Boolean;
begin
  Result := not RebootPending;
end;

function RestartHidden: Boolean;
begin
  Result := WizardSilent and CanLaunch and (ExpandConstant('{param:MFRESTART|}') = 'tray');
end;

function RestartVisible: Boolean;
begin
  Result := WizardSilent and CanLaunch and (ExpandConstant('{param:MFRESTART|}') = 'open');
end;


procedure CreateProgress;
var I, Top: Integer; Title: String; Line: TPanel;
begin
  Title := CustomMessage('Installing');
  if WizardSilent then Title := CustomMessage('Updating');
  Progress := ScreenPanel;
  Header(Progress);
  LabelText(Progress,Title,36,64,640,50,31,False,True);
  PercentLabel := LabelText(Progress,'0 %',660,64,120,50,26,True,True);
  Track := TPanel.Create(Progress);
  Track.Parent := Progress;
  Track.BevelOuter := bvNone; Track.ParentBackground := False; Track.StyleElements := [];
  Track.Color := $403D3C;
  Track.SetBounds(X(36),Y(119),X(740),Y(7));
  Fill := TPanel.Create(Track);
  Fill.Parent := Track; Fill.BevelOuter := bvNone; Fill.ParentBackground := False;
  Fill.StyleElements := []; Fill.Color := Gold;
  Fill.SetBounds(0,0,1,Track.Height);

  PercentLabel.Alignment := taRightJustify;
  for I := 0 to 5 do begin
    Top := 152 + 45 * I;
    Markers[I] := LabelText(Progress,'',34,Top-3,25,32,21,True,False);
    Markers[I].Font.Name := 'Segoe UI Symbol';
    Steps[I] := LabelText(Progress,'',68,Top,510,37,16,False,False);
    States[I] := LabelText(Progress,'',581,Top,195,37,15,False,False);
    States[I].Alignment := taRightJustify;
  end;
  Steps[0].Caption := CustomMessage('PackageCheck');
  Steps[1].Caption := CustomMessage('DeviceCheck');
  Steps[2].Caption := CustomMessage('DeviceInstall');
  Steps[3].Caption := CustomMessage('AppFiles');
  Steps[4].Caption := CustomMessage('Sources');
  Steps[5].Caption := CustomMessage('Shortcuts');
  Line := TPanel.Create(Progress);
  Line.Parent := Progress; Line.BevelOuter := bvNone;
  Line.StyleElements := []; Line.ParentBackground := False;
  Line.Color := Track.Color; Line.SetBounds(X(36),Y(433),X(740),1);
  Detail := LabelText(Progress,'',36,459,550,42,15,False,False);
  Detail.Font.Color := $C4C2C1;
  CancelAction := ActionButton(Progress,580,445,SetupMessage(msgButtonCancel),False);
  CancelAction.OnClick := @CancelSetup;
  CancelAction.Visible := not WizardSilent;
  Phase := -1;
end;

procedure SetPhase(Index: Integer);
var I: Integer;
begin
  if (Progress = nil) or (Phase = Index) then Exit;
  Phase := Index;
  for I := 0 to 5 do begin
    Steps[I].Font.Style := [];
    Steps[I].Font.Color := Ivory;
    States[I].Font.Color := Ivory;
    Markers[I].Font.Color := Gold;
    if I < Index then begin
      Markers[I].Caption := '✓';
      States[I].Caption := CustomMessage('Complete');
      if (I = 2) and DriverSkipped then States[I].Caption := CustomMessage('Present');
      if (I = 2) and RebootPending then States[I].Caption := CustomMessage('RestartNeeded');
    end else if I = Index then begin
      Markers[I].Caption := '◉';
      States[I].Caption := CustomMessage('Active');
      States[I].Font.Color := Gold;
      Steps[I].Font.Style := [fsBold];
    end else begin
      Markers[I].Caption := '○';
      Markers[I].Font.Color := $888786;
      Steps[I].Font.Color := $BAB8B6;
      States[I].Font.Color := $BAB8B6;
      States[I].Caption := CustomMessage('Pending');
    end;
  end;
  if Index < 3 then Detail.Caption := 'usbip-win2 0.9.8.1'
  else if Index = 3 then Detail.Caption := 'MicFilter · Rust · RNNoise'
  else if Index = 4 then Detail.Caption := CustomMessage('Sources')
  else Detail.Caption := 'MicFilter';
  CancelAction.Enabled := (Index >= 3) and (Index < 6) and WizardForm.CancelButton.Enabled;
  Progress.Refresh;
end;

procedure StartFiles;
begin
  SetPhase(3);
end;

procedure StartSources;
begin
  SetPhase(4);
end;

procedure StartShortcut;
begin
  SetPhase(5);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var Helper: String; Code: Integer;
begin
  Result := CustomMessage('DriverError');
  if CheckForMutexes('Local\FifineRNNoise4UI') then begin
    Result := CustomMessage('QuitFirst');
    Exit;
  end;
  DriverSkipped := False;
  if Progress <> nil then begin
    Progress.Visible := True;
    Progress.BringToFront;
    SetPhase(0);
  end;
  try
    Helper := ExpandConstant('{tmp}\Controller.exe');
    if not FileExists(Helper) then ExtractTemporaryFile('Controller.exe');
    if CompareText(GetSHA256OfFile(Helper),'{#ControllerHash}')<>0 then Exit;
    if not Exec(Helper,'--check',ExpandConstant('{tmp}'),SW_HIDE,ewWaitUntilTerminated,Code) then Exit;
    if Code<>0 then Exit;
    SetPhase(1);
    DriverSkipped := DriverPresent;
    if DriverSkipped then begin Result := ''; Exit; end;
    // Never change system drivers during an unattended installation.
    if WizardSilent then Exit;
    if RegKeyExists(HKLM,'SYSTEM\CurrentControlSet\Services\usbip2_ude') or
       RegKeyExists(HKLM,'SYSTEM\CurrentControlSet\Services\usbip2_filter') then Exit;
    SetPhase(2);
    WizardForm.PreparingLabel.Caption := CustomMessage('Installing')+' · usbip-win2 0.9.8.1';
    if not ShellExec('runas',Helper,'--install',ExpandConstant('{sys}'),SW_SHOWNORMAL,ewWaitUntilTerminated,Code) then Exit;
    if Code = 3010 then begin
      RebootPending := True;
      Result := '';
    end else if (Code = 0) and DriverPresent then Result := ''
    else Result := Result + ' (' + IntToStr(Code) + ')';
  finally
    if Progress <> nil then Progress.Visible := False;
  end;
end;
procedure InitializeWizard;
var FileName, InstalledVersion, SavedSkin: String; W, H, I: Integer;
begin
  Existing := RegQueryStringValue(HKCU, LegacyKey+'_is1', 'DisplayVersion',InstalledVersion);
  if WizardSilent then begin
    if RestartVisible and (ExpandConstant('{param:MFINLINE|}') <> '1') then begin
      ExtractTemporaryFile('logo.bmp');
      CreateProgress;
    end;
    Exit;
  end;
  Intro := CreateCustomPage(wpSelectDir, '{#AppName}', '');
  Appearance := CreateCustomPage(Intro.ID, CustomMessage('Appearance'), '');
  Hero := ScreenPanel;
  SameVersion := Existing and (InstalledVersion = '{#Version}');
  MaintenanceTitle := CustomMessage('Repair');
  if Existing and (InstalledVersion <> '{#Version}') then MaintenanceTitle := CustomMessage('Update');
  ExtractTemporaryFile('logo.bmp');
  ExtractTemporaryFile('hero.bmp');
  Header(Hero);
  Sheet := TBitmap.Create;
  Sheet.LoadFromFile(ExpandConstant('{tmp}\hero.bmp'));
  Buffer := TBitmap.Create; Buffer.Width := 456; Buffer.Height := 304;
  Callback := CreateCallback(@Animate); LastFrame := -1;
  Picture := TBitmapImage.Create(Hero);
  Picture.Parent := Hero;
  Picture.Stretch := True;
  Picture.BackColor := Graphite;
  W := X(456);
  H := W * 2 div 3;
  Picture.SetBounds(X(346), Y(267)-H div 2, W, H);
  LabelText(Hero, '{#AppName}', 52, 152, 310, 90, 62, False, True);
  if SameVersion then begin
    InstallAction := ActionButton(Hero,50,264,CustomMessage('Change'),True);
    ActionButton(Hero,50,326,MaintenanceTitle,True).OnClick := @Maintain;
  end else begin
    LabelText(Hero, CustomMessage('Tagline'), 53, 249, 308, 60, 16, False, False);
    if Existing then InstallAction := ActionButton(Hero,50,310,MaintenanceTitle,True)
    else InstallAction := ActionButton(Hero, 50, 310, CustomMessage('BeginSetup'), True);
  end;
  Gallery := ScreenPanel;
  Header(Gallery);
  LabelText(Gallery, CustomMessage('Appearance'), 24, 52, 766, 40, 25, False, True);
  SkinIds[0] := 'orbit';
  SkinIds[1] := 'seraphine';
  SkinIds[2] := 'vesper-rose';
  SkinIds[3] := 'vesper-lame';
  SkinIds[4] := 'vesper-dechue';
  SkinIds[5] := 'seraphine-lame';
  if ActiveLanguage = 'fr' then SkinFiles[0] := 'skin-default.bmp'
  else SkinFiles[0] := 'skin-' + ActiveLanguage + '.bmp';
  RegQueryStringValue(HKCU,SettingsKey,'Skin',SavedSkin);
  for I := 0 to 5 do begin
    if I > 0 then begin
      FileName := 'skin-' + SkinIds[I];
      if ActiveLanguage <> 'fr' then FileName := FileName + '-' + ActiveLanguage;
      SkinFiles[I] := FileName + '.bmp';
    end;
    ExtractTemporaryFile(SkinFiles[I]);
    if CompareText(SkinIds[I],SavedSkin) = 0 then InitialSkin := I;
    Choices[I] := TBitmapButton.Create(Gallery);
    Choices[I].Parent := Gallery;
    Choices[I].BackColor := Graphite;
    Choices[I].Cursor := crHand;
    Choices[I].OnClick := @ChooseSkin;
    Thumbnails[I] := TBitmap.Create;
    Thumbnails[I].LoadFromFile(ExpandConstant('{tmp}\') + SkinFiles[I]);
  end;
  Choices[0].Caption := 'Orbit';
  Choices[1].Caption := 'Séraphine Satin';
  Choices[2].Caption := 'Vesper Rosé';
  Choices[3].Caption := 'Vesper Lame';
  Choices[4].Caption := 'Vesper Déchue';
  Choices[5].Caption := 'Séraphine Lame';
  SkinIndex := InitialSkin;
  GallerySelection := LabelText(Gallery, Choices[InitialSkin].Caption,225,467,364,30,15,True,False);
  GalleryBack := ActionButton(Gallery, 18, 458, CustomMessage('Previous'), False);
  if SameVersion then begin
    ContinueAction := ActionButton(Gallery,600,458,CustomMessage('Apply'),True);
    ContinueAction.OnClick := @ApplyOnly;
  end else ContinueAction := ActionButton(Gallery,600,458,CustomMessage('ContinueSetup'),True);
  Review := ScreenPanel;
  Header(Review);
  if Existing then LabelText(Review, MaintenanceTitle,34,76,750,56,30,False,True)
  else LabelText(Review,CustomMessage('Prepare'),34,76,750,56,30,False,True);
  LabelText(Review,'{#AppName}  {#Version}   ·   Windows x64',36,154,740,38,20,False,True);
  ReviewSkin := LabelText(Review,'',36,196,732,40,16,False,False);
  if DriverPresent then FileName := CustomMessage('DriverOK')
  else FileName := CustomMessage('DriverMissing');
  LabelText(Review,'usbip-win2   ·   '+FileName,36,264,740,42,18,False,True);
  FileName := SetupMessage(msgReadyLabel1);
  if DriverPresent and (ActiveLanguage='fr') then FileName := 'Windows peut sélectionner MicFilter comme microphone par défaut pendant son fonctionnement.';
  LabelText(Review,FileName,36,308,722,100,16,False,False);
  ActionButton(Review,18,445,CustomMessage('Previous'),False);
  if Existing then FileName := MaintenanceTitle else FileName := CustomMessage('BeginSetup');
  ActionButton(Review,604,445,FileName,True);

  CreateProgress;
  Finished := ScreenPanel;
  Header(Finished);
  LabelText(Finished,CustomMessage('Ready'),26,174,762,65,32,True,True);
  FinishNote := LabelText(Finished,CustomMessage('Usage'),63,257,688,68,17,True,False);
  LaunchAction := ActionButton(Finished,301,346,CustomMessage('Open'),True);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if WizardSilent then begin
    if Progress = nil then Exit;
    Progress.Visible := CurPageID = wpInstalling;
    if Progress.Visible then begin
      Progress.BringToFront;
      StartFiles;
      UpdateCaption := '{#AppName} · ' + CustomMessage('Updating');
      LastUpdatePercent := -1;
      WizardForm.Caption := UpdateCaption;
      WizardForm.PageNameLabel.Caption := CustomMessage('Updating');
      WizardForm.PageDescriptionLabel.Caption := '{#AppName}  {#Version}';
    end;
    Exit;
  end;
  StopAnimation;
  Hero.Visible := CurPageID = Intro.ID;
  if (CurPageID <> Appearance.ID) and (GalleryExtra > 0) then SizeGallery(False);
  if CurPageID = Appearance.ID then SizeGallery(True);
  Gallery.Visible := CurPageID = Appearance.ID;
  Review.Visible := CurPageID = wpReady;
  Progress.Visible := CurPageID = wpInstalling;
  Finished.Visible := CurPageID = wpFinished;
  if Review.Visible then begin
    ReviewSkin.Caption := CustomMessage('Filter')+'   ·   RNNoise     /     Rust     /     '+Choices[SkinIndex].Caption;
    WizardForm.ActiveControl := WizardForm.NextButton;
  end;
  if Hero.Visible then begin
    Repairing := False;
    Hero.BringToFront;
    Animate(0,0,0,0);
    TimerID := SetTimer(0,0,40,Callback);
  end;
  if Gallery.Visible then Gallery.BringToFront;
  if Review.Visible then Review.BringToFront;
  if Progress.Visible then begin Progress.BringToFront; StartFiles; end;
  if Finished.Visible then begin
    if RebootPending then begin
      FinishNote.Caption := CustomMessage('DriverRestart');
      LaunchAction.Visible := False;
      ActionButton(Finished,301,346,CustomMessage('FinishNow'),True);
    end;
    Finished.BringToFront;
  end;
end;

procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var N: Integer;
begin
  if MaxProgress <= 0 then Exit;
  N := Round(100.0 * CurProgress / MaxProgress);
  if (Progress <> nil) and (Phase < 6) and (N > 99) then N := 99;
  if WizardSilent then begin
    if (UpdateCaption <> '') and (N <> LastUpdatePercent) then begin
      WizardForm.Caption := UpdateCaption + '  ' + IntToStr(N) + ' %';
      LastUpdatePercent := N;
    end;
  end;
  if Progress = nil then Exit;
  PercentLabel.Caption := IntToStr(N)+' %';
  Fill.Width := Track.Width * N div 100;
end;

function SaveLanguage: Boolean;
begin
  Result := not WizardSilent or not RegValueExists(HKCU, SettingsKey, 'Language');
end;

function SaveSkin: Boolean;
begin
  Result := (not WizardSilent and not Repairing) or not RegValueExists(HKCU, SettingsKey, 'Skin');
end;


function StartupEnabled: Boolean;
var Preference: AnsiString;
begin
  Result := RegValueExists(HKCU, RunKey, 'Hushfin') or RegValueExists(HKCU, RunKey, 'RNNoise4');
  // An absent Run value on upgrade is an intentional opt-out, even if the
  // application has never written its preferences or a stale backup exists.
  if Result or Existing then Exit;
  if LoadStringFromFile(ExpandConstant('{localappdata}\Hushfin\niveau.startup'), Preference) then
    Result := Preference = '1'
  else
    Result := not FileExists(ExpandConstant('{localappdata}\Hushfin\niveau.txt'));
end;
procedure CurStepChanged(Step: TSetupStep);
var OldPath, OldCmd: String;
begin
  if (Step = ssPostInstall) and (Progress <> nil) then begin
    if UpdateCaption <> '' then WizardForm.Caption := UpdateCaption + '  100 %';
    PercentLabel.Caption := '100 %';
    Fill.Width := Track.Width;
    SetPhase(6);
  end;
  if (Step = ssPostInstall) and FileExists(ExpandConstant('{app}\Hushfin.exe')) then begin
    DeleteFile(ExpandConstant('{userprograms}\Hushfin.lnk'));
    DeleteFile(ExpandConstant('{app}\Hushfin.exe'));
    DeleteFile(ExpandConstant('{app}\Hushfin.dll'));
    DeleteFile(ExpandConstant('{app}\Hushfin.runtimeconfig.json'));
    DeleteFile(ExpandConstant('{app}\Hushfin.deps.json'));
  end;
  if (Step = ssPostInstall) and FileExists(ExpandConstant('{app}\RNNoise4.exe')) then begin
    if RegQueryStringValue(HKCU, RunKey, 'RNNoise4', OldCmd) then
      if CompareText(OldCmd, ExpandConstant('"{app}\RNNoise4.exe" --tray')) = 0 then RegDeleteValue(HKCU, RunKey, 'RNNoise4');
    DeleteFile(ExpandConstant('{userprograms}\RNNoise.lnk'));
    DeleteFile(ExpandConstant('{app}\RNNoise4.exe'));
    DeleteFile(ExpandConstant('{app}\RNNoise4.dll'));
    DeleteFile(ExpandConstant('{app}\RNNoise4.runtimeconfig.json'));
    DeleteFile(ExpandConstant('{app}\RNNoise4.deps.json'));
  end;
  if (Step = ssPostInstall) and RegQueryStringValue(HKCU, LegacyKey, 'InstallLocation', OldPath) then
    if CompareText(OldPath, ExpandConstant('{app}')) = 0 then RegDeleteKeyIncludingSubkeys(HKCU, LegacyKey);
end;
function InitializeUninstall: Boolean;
begin
  Result := not CheckForMutexes('Local\FifineRNNoise4UI');
  if not Result then SuppressibleMsgBox(CustomMessage('QuitFirst'),mbError,MB_OK,IDOK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var Cmd: String;
begin
  if (Step = usPostUninstall) and RegQueryStringValue(HKCU, RunKey, 'Hushfin', Cmd) then
    if CompareText(Cmd, ExpandConstant('"{app}\{#Exe}" --tray')) = 0 then begin
      if DirExists(ExpandConstant('{localappdata}\Hushfin')) then
        SaveStringToFile(ExpandConstant('{localappdata}\Hushfin\niveau.startup'), '1', False);
      RegDeleteValue(HKCU, RunKey, 'Hushfin');
    end;
end;
