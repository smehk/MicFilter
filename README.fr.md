<p align="center"><img src="docs/readme/micfilter.svg" width="960" alt="MicFilter · Réduction du bruit du micro pour Windows"></p>

<p align="center"><a href="README.md" lang="en">English</a> · <b>Français</b></p>

<p align="center"><strong>Atténuez les bruits de clavier et de ventilation pendant vos appels, vos parties et vos streams.</strong><br>
MicFilter traite le son sur votre processeur, sans compte ni carte graphique dédiée.</p>

<p align="center"><a href="https://github.com/smehk/MicFilter/releases/download/v1.8.0/MicFilter-Setup.exe"><img src="docs/readme/setup-fr.svg" width="338" alt="Télécharger pour Windows x64"></a><br>
<sub><a href="https://github.com/smehk/MicFilter/releases/tag/v1.8.0">Préversion 1.8.0</a> · Windows x64 · 6 apparences · 7 langues · Pilote USB inclus</sub></p>

<p align="center"><img src="docs/readme/signal.svg" width="960" alt="Microphone → MicFilter → Discord, OBS ou un jeu"></p>

<p align="center">Dans Discord, OBS ou votre jeu, choisissez <strong>MicFilter (MicFilter)</strong> comme microphone.</p>

## Six thèmes dans un seul installeur

Choisissez un thème à l’installation ou changez-en à tout moment dans **Paramètres → Apparence**. Les six utilisent le même moteur audio. Vous conservez votre micro et votre niveau de réduction du bruit.

<table align="center">
<tr>
<td width="50%" align="center" valign="middle">
<strong>Orbit</strong><br>
<img src="docs/readme/orbit.png" width="410" alt="Cadran compact sur fond graphite"><br>
<sub>Cliquez sur une graduation ou tournez le cadran.</sub>
</td>
<td width="50%" align="center" valign="middle">
<strong>Vesper Rosé</strong><br>
<img src="docs/readme/vesper-rose.png" width="410" alt="Jauge circulaire rouge sur fond noir"><br>
<sub>Glissez vers le haut pour renforcer le filtre.</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="middle">
<strong>Vesper Lame</strong><br>
<img src="docs/readme/vesper-lame.png" width="410" alt="Lame graduée de 100 à 0 %"><br>
<sub>Glissez vers la gauche pour renforcer le filtre.</sub>
</td>
<td width="50%" align="center" valign="middle">
<strong>Vesper Déchue</strong><br>
<img src="docs/readme/vesper-dechue.png" width="410" alt="Vesper Déchue"><br>
<sub>Glissez vers le haut pour renforcer le filtre.</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="middle">
<strong>Séraphine Satin</strong><br>
<img src="docs/readme/seraphine.png" width="410" alt="Anneau rose entouré d’ailes blanches"><br>
<sub>Faites glisser le petit nœud le long de l’anneau.</sub>
</td>
<td width="50%" align="center" valign="middle">
<strong>Séraphine Lame</strong><br>
<img src="docs/readme/seraphine-lame.png" width="410" alt="Séraphine Lame"><br>
<sub>Glissez vers le haut pour renforcer le filtre.</sub>
</td>
</tr>
</table>

Vous préférez la molette ? Survolez le cadran ou la lame et faites défiler pour régler le filtre par paliers de 20 %.

## Installer MicFilter

**Windows 10 (1903 ou ultérieur) et Windows 11, en x64.** Un seul fichier permet l’installation hors ligne. Il contient MicFilter, le moteur audio et le pilote usbip-win2 0.9.8.1.

> [!IMPORTANT]
> La mise à jour a été testée avec le pilote déjà présent. La première installation sur un PC vierge reste à valider. L’installeur et son assistant d’élévation ne sont pas signés. Le pilote signé par Microsoft peut affecter les concentrateurs USB 3 et reste installé après la désinstallation de MicFilter. [Détails sur le pilote](docs/Controle-USB.md)

Lancez **MicFilter-Setup.exe**, puis choisissez votre langue et votre thème. Si le pilote manque, Windows demandera une autorisation administrateur. Un redémarrage peut être nécessaire.

### Régler votre microphone

<table align="center">
<tr>
<td width="44%" align="center"><img src="docs/apercus/settings-fr.png" width="410" alt="Paramètres avec Apparence et Tester ma voix"></td>
<td width="56%">

**1. Choisissez votre micro** dans MicFilter. Commencez à 80 % et ajustez le filtre en parlant.

**2. Écoutez votre voix** dans **Paramètres → Tester ma voix**. Parlez pendant cinq secondes en tapant au clavier. Comparez **Avant** et **Après** au casque.

**3. Ouvrez votre application vocale** et vérifiez que l’entrée sélectionnée est **MicFilter (MicFilter)**. Windows peut changer automatiquement le micro par défaut.

</td>
</tr>
</table>

## Bon à savoir

**Mises à jour.** Si vous utilisez la version 1.6.x ou une version antérieure, quittez MicFilter depuis la zone de notification et lancez cet installeur une fois. À partir de la version 1.7.0, MicFilter consulte GitHub au lancement. Il vérifie la signature du manifeste et l’empreinte du téléchargement, installe la mise à jour puis redémarre l’application. Cette opération interrompt brièvement le micro. Depuis la version 1.8.0, le téléchargement et la vérification s’affichent dans MicFilter. L’application se ferme brièvement pendant le remplacement silencieux des fichiers. Le démarrage avec Windows reste silencieux. Vous pouvez désactiver **Mises à jour automatiques** dans les paramètres. Le son reste sur votre PC.

<details>
<summary><strong>Que montre le cadran ?</strong></summary>

Le pourcentage indique la réduction choisie, par pas de 20 %. Le niveau sonore transmis au micro virtuel apparaît sur l’arc intérieur d’Orbit ou sur les petites barres des autres thèmes. Un bruit entièrement filtré ne fait pas bouger cet indicateur. Discord peut appliquer son propre seuil de détection.

**Son brut** désactive le filtre. Le micro reste ouvert. Cliquez de nouveau pour retrouver le réglage précédent.

</details>

<details>
<summary><strong>Où va le son pendant le test vocal ?</strong></summary>

Le micro reste actif pendant l’essai. En appel, les autres personnes peuvent vous entendre. La lecture utilise la sortie multimédia par défaut de Windows.

MicFilter traite le son sur le PC, sans télémétrie. Les deux pistes restent en mémoire et sont effacées dès que vous quittez les paramètres, relancez le test ou atteignez une minute après la prise. [Guide du test vocal](docs/Essai.md)

</details>

<details>
<summary><strong>Comment laisser MicFilter actif en arrière-plan ?</strong></summary>

**−** réduit la fenêtre dans la barre des tâches. **×** la masque dans la zone de notification. **Quitter** déconnecte le micro virtuel. Le démarrage avec Windows est activé par défaut et se règle dans les paramètres.

En mode automatique, MicFilter suit le micro de communication de Windows ou cherche une autre entrée disponible. Si vous avez choisi un micro précis, MicFilter attend sa reconnexion.

</details>

<details>
<summary><strong>Comment mettre à jour ou réparer MicFilter ?</strong></summary>

Quittez MicFilter depuis la zone de notification, puis relancez l’installeur. **Réparer** réinstalle la même version. **Mise à jour** apparaît si la version diffère. Les préférences sont conservées.

</details>

## Pour contribuer

WASAPI alimente RNNoise via le module de Werman. Le micro virtuel transmet un flux PCM mono 16 bits à 48 kHz. À 0 %, le signal contourne le VST et conserve un retard de 1 440 échantillons pour rester aligné avec le son filtré. Ces 30 ms précèdent les délais de transport et de l’application vocale.

### Compiler et tester sous Windows x64

Utilisez PowerShell 7 et une version récente de Rust. L’application est dans `rust/` ; `src/` conserve l’ancienne version C# comme référence.

```powershell
pwsh -File Build.ps1
pwsh -File tests/Windows.ps1 -Exe builds/publish/MicFilter.exe
cargo test --manifest-path rust/Cargo.toml
```

Conservez ensemble les fichiers de `builds/publish`. Pour créer l’installeur, ajoutez Python 3, le compilateur .NET Framework x64 et Inno Setup 7 avec `ISCC.exe` dans le PATH. La première création du paquet télécharge et vérifie le pilote.

```powershell
pwsh -File Build.ps1 -Package -Compiler (Get-Command ISCC.exe).Source
```

**Essais prioritaires** sur Windows 10 et 11 avec une installation vierge, une reconnexion USB après veille et une mesure de latence de bout en bout pendant les appels longs. Pour [signaler un problème](https://github.com/smehk/MicFilter/issues), indiquez la version de Windows, le modèle du micro et les étapes pour reproduire le problème.

[Chaîne audio](docs/Audio.md) · [Rapports de test](docs/Validation.md) · [Historique](CHANGELOG.md) · [Licences tierces](docs/Licences.md)

[MicFilter](https://github.com/smehk/MicFilter) · [@smehk](https://github.com/smehk) · [GPL v3](LICENSE)
