<p align="center"><img src="docs/readme/micfilter.svg" width="960" alt="MicFilter · Réduction du bruit du micro pour Windows"></p>

<p align="center"><a href="README.md" lang="en">English</a> · <b>Français</b></p>

<p align="center"><strong>Atténuez les bruits de clavier et de ventilation pendant vos appels, vos parties et vos streams.</strong><br>
MicFilter traite le son sur votre processeur, sans compte ni carte graphique dédiée.</p>

<p align="center"><a href="https://github.com/smehk/MicFilter/releases/download/v1.7.0/MicFilter-Setup.exe"><img src="docs/readme/setup-fr.svg" width="338" alt="Télécharger pour Windows x64"></a><br>
<sub><a href="https://github.com/smehk/MicFilter/releases/tag/v1.7.0">Préversion 1.7.0</a> · Windows x64 · 4 apparences · 7 langues · Pilote USB inclus</sub></p>

<p align="center"><img src="docs/readme/signal.svg" width="960" alt="Microphone → MicFilter → Discord, OBS ou un jeu"></p>

<table align="center">
<tr>
<td width="50%" align="center"><img src="docs/readme/orbit.png" width="410" alt="Micro USB avec réduction du bruit à 100 %"><br><strong>Choisissez votre micro</strong><br><sub>Réglez la réduction à la molette sur le cadran.</sub></td>
<td width="50%" align="center"><img src="docs/apercus/settings-fr.png" width="410" alt="Paramètres avec les boutons Parler 5 s, Avant et Après"><br><strong>Écoutez la différence</strong><br><sub>Comparez les mêmes cinq secondes avec et sans filtre.</sub></td>
</tr>
</table>

<p align="center"><img src="docs/readme/seraphine.png" width="32%" alt="Séraphine Satin"> <img src="docs/readme/vesper-rose.png" width="32%" alt="Vesper Rosé"> <img src="docs/readme/vesper-lame.png" width="32%" alt="Vesper Lame"></p>

Choisissez **Orbit**, **Séraphine Satin**, **Vesper Rosé** ou **Vesper Lame** à l’installation ou dans **Paramètres → Apparence**. Utilisez la molette sur tous les thèmes. Sur Vesper Rosé, faites glisser le niveau verticalement. Sur Vesper Lame, déplacez-vous vers la gauche pour renforcer le filtre.

<p align="center">Dans Discord, OBS ou votre jeu, sélectionnez <strong>MicFilter (MicFilter)</strong> comme entrée audio.</p>

## Installer MicFilter

**Windows 10 (1903 ou ultérieur) et Windows 11, en x64.** Un seul fichier permet l’installation hors ligne. Il contient MicFilter, .NET 10, le moteur audio et le pilote usbip-win2 0.9.8.1.

> [!IMPORTANT]
> La mise à jour a été testée avec le pilote déjà présent. La première installation sur un PC vierge reste à valider. L’installeur et son assistant d’élévation ne sont pas signés. Le pilote signé par Microsoft peut affecter les concentrateurs USB 3 et reste installé après la désinstallation de MicFilter. [Détails sur le pilote](docs/Controle-USB.md)

1. Lancez **MicFilter-Setup.exe** et choisissez la langue. Si le pilote manque, Windows demandera une autorisation administrateur. Un redémarrage peut être nécessaire.
2. Ouvrez MicFilter et sélectionnez votre micro physique. Essayez **100 %** puis descendez à **80 %** si le début des mots s’entend mal.
3. Ouvrez **Paramètres → Tester ma voix**. Parlez, faites une pause et tapez quelques mots au clavier. Écoutez **Avant** puis **Après** au casque.
4. Vérifiez l’entrée de votre application vocale avant de rejoindre un appel. Windows peut sélectionner automatiquement le micro virtuel par défaut.

## Bon à savoir

**Mises à jour.** Si vous utilisez la version 1.6.x ou une version antérieure, quittez MicFilter depuis la zone de notification et lancez cet installeur une fois. À partir de la version 1.7.0, MicFilter consulte GitHub au lancement. Il vérifie la signature du manifeste et l’empreinte du téléchargement, installe la mise à jour puis redémarre l’application. Cette opération interrompt brièvement le micro. Le démarrage avec Windows reste silencieux. Vous pouvez désactiver **Mises à jour automatiques** dans les paramètres. Le son reste sur votre PC.

<details>
<summary><strong>Que montre le cadran ?</strong></summary>

Le pourcentage indique la réduction choisie, par pas de 20 %. L’arc intérieur suit le son transmis au micro virtuel. Un bruit entièrement filtré ne le fait pas bouger. Discord peut appliquer son propre seuil de détection.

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

Utilisez PowerShell 7 et le SDK .NET 10. La première compilation récupère les dépendances sur NuGet.

```powershell
pwsh -File Build.ps1
pwsh -File tests/Windows.ps1 -Exe builds/publish/MicFilter.exe
dotnet run --project tests/Dsp -c Release
```

Conservez ensemble les fichiers de `builds/publish`. Pour créer l’installeur, ajoutez Python 3, le compilateur .NET Framework x64 et Inno Setup 7 avec `ISCC.exe` dans le PATH. La première création du paquet télécharge et vérifie le pilote.

```powershell
pwsh -File Build.ps1 -Package -Compiler (Get-Command ISCC.exe).Source
```

**Essais prioritaires** sur Windows 10 et 11 avec une installation vierge, une reconnexion USB après veille et une mesure de latence de bout en bout pendant les appels longs. Pour [signaler un problème](https://github.com/smehk/MicFilter/issues), indiquez la version de Windows, le modèle du micro et les étapes pour reproduire le problème.

[Chaîne audio](docs/Audio.md) · [Rapports de test](docs/Validation.md) · [Historique](CHANGELOG.md) · [Licences tierces](docs/Licences.md)

[MicFilter](https://github.com/smehk/MicFilter) · [@smehk](https://github.com/smehk) · [GPL v3](LICENSE)
