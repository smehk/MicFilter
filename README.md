<p align="center"><img src="docs/readme/micfilter.svg" width="960" alt="MicFilter · Réduction du bruit du micro pour Windows"></p>

<p align="center"><strong>Garde ta voix, atténue le clavier et les bruits de fond.</strong><br>
<sub>Windows x64 · 7 langues · Traitement local sur le processeur · Sans compte</sub></p>

<p align="center"><a href="https://github.com/smehk/MicFilter/releases/download/v1.6.0/MicFilter-Setup.exe"><strong>Télécharger MicFilter pour Windows x64</strong></a><br><sub>Version de test 1.6.0 · Pilote USB inclus · Première installation sur PC vierge à valider</sub></p>

<p align="center"><img src="docs/readme/signal.svg" width="960" alt="Ton micro → MicFilter → Discord, OBS, jeux et applications vocales"></p>

<table>
<tr>
<td width="50%" align="center"><img src="docs/readme/orbit.png" width="410" alt="Écran principal avec micro USB, réduction à 100 % et bouton Son brut"><br><strong>Choisis ton micro</strong><br><sub>Règle le filtre à la molette, de 0 à 100 %.</sub></td>
<td width="50%" align="center"><img src="docs/apercus/settings-fr.png" width="410" alt="Paramètres avec les boutons Parler 5 s, Avant et Après"><br><strong>Écoute la différence</strong><br><sub>Parle cinq secondes, puis compare Avant et Après.</sub></td>
</tr>
</table>

<p align="center">Dans ton application vocale, choisis <strong>MicFilter (MicFilter)</strong> comme entrée.</p>

<p align="center"><img src="docs/readme/installation.png" width="620" alt="Accueil de l’installeur avec la mascotte, le petit micro et le bouton Installer"></p>

## Avant de commencer

**Un seul fichier à télécharger** pour Windows 10 x64 (1903 ou ultérieur) et Windows 11 x64. MicFilter-Setup.exe contient l’application, .NET 10, le moteur audio et les deux composants du pilote usbip-win2 0.9.8.1. L’installation peut se faire hors ligne. Aucun logiciel audio tiers ou GPU dédié n’est requis.

**Version expérimentale.** Le programme d’installation et son assistant d’élévation ne sont pas signés. Le pilote est signé par Microsoft. S’il manque, Windows demandera une autorisation administrateur. Ce pilote système peut affecter les concentrateurs USB 3 et reste présent après la désinstallation de MicFilter. Un redémarrage peut être nécessaire. Le nouveau parcours sur PC vierge n’a pas encore été validé. [Détails et limites](docs/Controle-USB.md)

1. Si MicFilter tourne déjà, quitte-le depuis la zone de notification avant une mise à jour. Lance **MicFilter-Setup.exe** et choisis ta langue. **Orbit** est la seule apparence disponible pour l’instant.
2. Sur une installation existante, **Modifier l’apparence** ouvre la sélection du thème sans réinstaller l’application. **Réparer** réinstalle les fichiers de la même version. **Mise à jour** apparaît si la version installée diffère.
3. Sélectionne ton micro physique et commence à **100 %**. Si ta voix perd en naturel ou que le début des mots disparaît, essaie **80 %**.
4. Dans **Paramètres → Tester ma voix**, parle doucement puis normalement. Fais une pause et tape quelques mots au clavier. Écoute le même passage au casque avec **Avant** puis **Après**. [Guide de l’essai](docs/Essai.md)

Windows peut sélectionner automatiquement MicFilter comme entrée par défaut à son lancement. Si tu es en appel, vérifie l’entrée choisie avant de continuer.

## Bon à savoir

<details>
<summary><strong>Le cadran et la barre de son</strong></summary>

Le pourcentage indique la réduction choisie. Clique, fais glisser ou tourne la molette pour passer d’un niveau à l’autre par pas de 20 %. L’arc intérieur suit le niveau de sortie du micro virtuel. Un bruit entièrement supprimé ne le fait pas bouger. Discord peut appliquer son propre seuil de détection.

**Son brut** désactive la réduction et laisse le micro ouvert. Clique de nouveau pour retrouver ton réglage.

</details>

<details>
<summary><strong>Réduire, masquer ou quitter</strong></summary>

<p align="center"><img src="docs/apercus/tray.png" width="268" alt="Menu de notification avec Afficher MicFilter, Démarrer avec Windows et Quitter"></p>

La fenêtre reste au-dessus des fenêtres ordinaires et se pilote à la souris. **−** la réduit dans la barre des tâches. **×** la masque dans la zone de notification. Dans les deux cas, ton micro reste actif. **Quitter** arrête le traitement et déconnecte le micro virtuel.

Le démarrage avec Windows est activé par défaut à la première installation. Tu peux le désactiver dans les paramètres ou depuis le menu de notification.

</details>

<details>
<summary><strong>Qui peut entendre mon essai vocal ?</strong></summary>

Pendant un appel, ton micro continue de transmettre. La lecture utilise la sortie multimédia de Windows. Si tu utilises VoiceMeeter Input, vérifie que le son rejoué va seulement dans ton casque.

MicFilter traite ta voix sur ton PC, sans télémétrie. Le test conserve les deux pistes uniquement en mémoire. Elles sont effacées dès que tu quittes les paramètres, quand tu refais une prise ou au bout d’une minute.

</details>

<details>
<summary><strong>Changement de micro et préférences</strong></summary>

En mode automatique, MicFilter suit le micro de communication de Windows ou cherche une autre entrée admissible. Si tu choisis un micro précis puis le débranches, MicFilter attend son retour.

Les paramètres proposent le français, l’anglais, l’espagnol, l’allemand, l’italien, le portugais et le turc. Pour désinstaller MicFilter, passe par **Applications installées** dans Windows. Tes préférences restent disponibles pour une réinstallation. Le contrôleur USB se gère séparément.

</details>

## Sous le capot

La capture WASAPI alimente RNNoise via le module de Werman. Le micro virtuel fournit un flux mono PCM 16 bits à 48 kHz. À 0 %, aucun bloc ne passe par le VST. Le chemin brut garde les 1 440 échantillons de retard du filtre pour aligner les deux signaux. Ces **30 ms** précèdent le transport et les délais des applications vocales. [Détail de la chaîne audio](docs/Audio.md)

Les préférences historiques restent dans `%LocalAppData%\Hushfin` et la langue et le thème sous `HKCU\Software\MicFilter`. L’identifiant d’installation `RNNoise4` est conservé pour les mises à jour.

### Compilation depuis le dépôt

Sur Windows x64, utiliser PowerShell 7 et le SDK .NET 10. Le script détecte aussi un SDK décompressé dans `builds/sdk`. La première restauration utilise NuGet sauf si les paquets sont déjà disponibles dans `builds` et que l’option `-Offline` est fournie.

```powershell
pwsh -File Build.ps1
```

L’exécutable est `builds/publish/MicFilter.exe`. Conserver ses fichiers voisins. Pour produire l’installeur, utiliser Inno Setup 7, le compilateur .NET Framework x64 de Windows et Python 3. La première compilation du paquet extrait les six fichiers depuis la distribution officielle vérifiée, sans exécuter son installeur. Les compilations suivantes réutilisent la copie vérifiée.

```powershell
pwsh -File Build.ps1 -Package -Compiler "chemin\ISCC.exe"
```

Pour reconstruire depuis une installation, extraire `Sources/AppSource.zip` dans un dossier vide. À sa racine, ouvrir `dependencies`. Y copier les fichiers texte et `PluginSource.zip` fournis dans `Sources`, puis `rnnoise_mono.dll` depuis le dossier installé. Exécuter les commandes ci-dessus. Les sources du module Werman 1.22 et son processus de compilation se trouvent dans `PluginSource.zip`.

L’animation de l’installeur utilise une planche de 32 images et une pupille dessinée en temps réel. Les fichiers BMP sont fournis. Leur régénération facultative utilise Node.js, Playwright Core et Edge via `node tools/RenderHero.cjs`. Les variantes de couleurs et les téléchargements dans la maquette HTML servent uniquement à la démonstration.

### Contrôles et limites

Depuis le dépôt complet, après compilation, exécuter les contrôles Windows et le banc audio hors ligne avec le même SDK.

```powershell
if (Test-Path builds/sdk/dotnet.exe) { $env:PATH = "$PWD\builds\sdk;$env:PATH" }
pwsh -File tests/Windows.ps1 -Exe builds/publish/MicFilter.exe
dotnet run --project tests/Dsp -c Release
```

Les [mesures audio](docs/Audio.md) et les [rapports de validation historiques](docs/Validation.md) indiquent les versions et les conditions des essais. Un résultat obtenu sur un prototype ne valide pas la version actuelle. Le moteur direct utilise uniquement la boucle locale et accepte la connexion du système Windows sur un identifiant aléatoire. Les fichiers du pilote sont intégrés uniquement à l’installeur Windows. Les outils de test restent dans le dépôt.

### Travaux à poursuivre

- Valider l’installation et le retrait du contrôleur sur des PC Windows 10 et 11 sans configuration audio préalable.
- Vérifier la sélection du micro par défaut, les reprises après veille et les reconnexions USB.
- Mesurer la latence de bout en bout et la stabilité sur plusieurs heures en appel, en jeu et dans OBS.

Projet libre de [@smehk](https://github.com/smehk) sous [GPL v3](LICENSE), indépendant de Xiph.Org, Werman et VB-Audio. Voir les [licences des dépendances](docs/Licences.md) et l’[historique](CHANGELOG.md).
