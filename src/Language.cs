using System;
using System.Collections.Generic;
using System.Globalization;
using Microsoft.Win32;

partial class Host
{
    const string LocaleKey = @"Software\MicFilter";
    static readonly Dictionary<string,string[]> Labels = new()
    {
        ["fr"] = "Français|Langue|Paramètres|Retour au micro|Démarrer avec Windows|Tester ma voix|Parler 5 s|Avant|Après|Annuler|Refaire|Arrêter|Voix brute|Filtrée|Son brut|Actif|Réduction du bruit|Afficher MicFilter|Quitter|Menu de notification|Masquer|Relancer la maquette|Installation de MicFilter|Installer|Modifiable ensuite dans les paramètres.|Installeur|Maquette · Micro simulé|Par défaut · Communications|Microphone USB|Microphone|Micro indisponible|Sortie indisponible|Essai interrompu|Connexion…|VB-CABLE requis|Sélectionner un micro|Essai local|Recherche de micros…|Audio indisponible".Split('|'),
        ["en"] = "English|Language|Settings|Back to microphone|Start with Windows|Test my voice|Speak for 5 s|Before|After|Cancel|Retry|Stop|Raw voice|Filtered|Raw audio|Active|Noise reduction|Show MicFilter|Quit|Tray menu|Hide|Restart preview|Install MicFilter|Install|You can change this later in Settings.|Installer|Preview · Simulated mic|Default · Communications|USB microphone|Microphone|Mic unavailable|Output unavailable|Test interrupted|Connecting…|VB-CABLE required|Select a microphone|Local test|Finding microphones…|Audio unavailable".Split('|'),
        ["es"] = "Español|Idioma|Ajustes|Volver al micrófono|Iniciar con Windows|Probar mi voz|Hablar 5 s|Antes|Después|Cancelar|Repetir|Detener|Voz original|Filtrada|Sin filtro|Activo|Reducción de ruido|Mostrar MicFilter|Salir|Menú de bandeja|Ocultar|Reiniciar la demo|Instalar MicFilter|Instalar|Puedes cambiarlo después en Ajustes.|Instalador|Demo · Micrófono simulado|Predeterminado · Comunicaciones|Micrófono USB|Micrófono|Micro no disponible|Sin salida|Prueba interrumpida|Conectando…|Se requiere VB-CABLE|Elige un micrófono|Prueba local|Buscando micrófonos…|Audio no disponible".Split('|'),
        ["de"] = "Deutsch|Sprache|Einstellungen|Zurück zum Mikrofon|Mit Windows starten|Stimme testen|5 s sprechen|Vorher|Nachher|Abbrechen|Erneut|Stopp|Original|Gefiltert|Ungefiltert|Aktiv|Rauschunterdrückung|MicFilter anzeigen|Beenden|Infobereich|Ausblenden|Vorschau neu starten|MicFilter installieren|Installieren|Später in den Einstellungen änderbar.|Installation|Vorschau · Mikrofon simuliert|Standard · Kommunikation|USB-Mikrofon|Mikrofon|Kein Mikrofon|Keine Ausgabe|Test unterbrochen|Verbinden…|VB-CABLE benötigt|Mikrofon auswählen|Lokaler Test|Mikrofone suchen…|Kein Audio".Split('|'),
        ["it"] = "Italiano|Lingua|Impostazioni|Torna al microfono|Avvia con Windows|Prova la mia voce|Parla per 5 s|Prima|Dopo|Annulla|Riprova|Ferma|Originale|Filtrata|Originale|Attivo|Riduzione del rumore|Mostra MicFilter|Esci|Menu di notifica|Nascondi|Riavvia anteprima|Installa MicFilter|Installa|Puoi cambiarla in seguito nelle impostazioni.|Installazione|Anteprima · Microfono simulato|Predefinito · Comunicazioni|Microfono USB|Microfono|Microfono assente|Uscita assente|Test interrotto|Connessione…|Serve VB-CABLE|Scegli un microfono|Test locale|Ricerca microfoni…|Audio non disponibile".Split('|'),
        ["pt"] = "Português (BR)|Idioma|Configurações|Voltar ao microfone|Iniciar com o Windows|Testar minha voz|Falar por 5 s|Antes|Depois|Cancelar|Repetir|Parar|Original|Filtrada|Sem filtro|Ativo|Redução de ruído|Mostrar MicFilter|Sair|Menu da bandeja|Ocultar|Reiniciar prévia|Instalar MicFilter|Instalar|Você pode alterar o idioma nas configurações.|Instalador|Prévia · Microfone simulado|Padrão · Comunicações|Microfone USB|Microfone|Microfone indisponível|Sem saída|Teste interrompido|Conectando…|Requer VB-CABLE|Escolha um microfone|Teste local|Buscando microfones…|Áudio indisponível".Split('|'),
        ["tr"] = "Türkçe|Dil|Ayarlar|Mikrofona dön|Windows ile başlat|Sesimi test et|5 sn konuş|Önce|Sonra|İptal|Tekrar|Durdur|Ham ses|Filtreli|Ham ses|Etkin|Gürültü azaltma|MicFilter’ı göster|Çıkış|Bildirim menüsü|Gizle|Önizlemeyi yeniden başlat|MicFilter kurulumu|Yükle|Dili daha sonra ayarlardan değiştirebilirsiniz.|Kurulum|Önizleme · Mikrofon simülasyonu|Varsayılan · İletişim|USB mikrofon|Mikrofon|Mikrofon yok|Çıkış yok|Test durduruldu|Bağlanıyor…|VB-CABLE gerekli|Mikrofon seç|Yerel test|Mikrofon aranıyor…|Ses yok".Split('|'),
    };
    static string language = "fr";
    static string L(int id) => Labels[language][id];
    static void LoadLanguage()
    {
        string code = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName;
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(LocaleKey);
            code = key?.GetValue("Language") as string ?? code;
        }
        catch (Exception) { }
        language = Labels.ContainsKey(code) ? code : "en";
    }
    static string StateLabel() => status switch
    {
        "Actif" => L(level == 0 ? 14 : 15),
        "Micro indisponible" => L(30),
        "Connexion…" => L(33),
        "VB-CABLE requis" => L(34),
        "Essai local" => L(36),
        "Audio indisponible" => L(38),
        _ => status
    };
}
