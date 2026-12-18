# Validation 1.8.0

- Windows, données simulées. Les six thèmes se sélectionnent depuis les paramètres. Les cinq thèmes décorés ont produit 30 rendus distincts sur les six crans. Les 42 aperçus de l’installeur ont été générés pour les sept langues.
- Progression simulée à 63 % dans la fenêtre principale, puis passage à 100 % et retour aux commandes. Contrôle du handle de fenêtre et du nombre de formulaires ouverts. Vérification du masquage, de la reprise, du menu et de 300 cycles de fermeture vers la zone de notification.
- Inno Setup sur fichiers factices. Galerie à six choix et états d’installation avec pilote simulé déjà présent. Aucun pilote installé lors de ces essais.
- Banc DSP hors ligne, 60 secondes synthétiques traitées en 308 ms sur un passage, sans allocation gérée détectée. Délai brut de 1 440 échantillons. Le test d’interface relève 438 ms de temps CPU sur la première seconde masquée après une série de changements de thème, malgré l’arrêt des minuteries contrôlées. Cette mesure inclut les travaux différés du processus de test. La consommation stabilisée du moteur en appel reste à mesurer.
- La mise à jour effective en condition réelle depuis GitHub, l’installation sur un PC vierge et les appels en direct restent à qualifier pour cette préversion.

# Validation 1.7.1

- Rendu WinForms hors ligne avec `MicFilter.exe --preview-motion` dans un dossier temporaire vide. Les trois séquences de 180 images utilisent les niveaux 20 → 80 → 40 → 100 → 0 → 60. Elles permettent de vérifier le déplacement et le retour au repos du liquide, du repère et du nœud. Aucun accès au microphone.
- Sur un passage du banc, durée moyenne de dessin de la fenêtre après la première image de 8,61 ms pour Séraphine Satin, 4,23 ms pour Vesper Rosé et 4,39 ms pour Vesper Lame. Ces chiffres concernent le rendu de captures à 96 ppp et ne mesurent pas la charge audio ni le nombre d’images réellement affichées par Windows.
- Tests Windows avec entrées simulées réussis pour les quatre thèmes, les six positions, la mise en pause dans les paramètres, le masquage et la reprise. Les effets décoratifs respectent la préférence de mouvement réduit de Windows.

# Validation 1.7.0

- Windows x64, signaux simulés et interface native. Les six clics de chaque nouveau thème produisent les valeurs attendues. Les 18 rendus sont distincts. La sélection des quatre apparences depuis les paramètres et le retour à Orbit ont réussi. Les contrôles incluent les sept langues, 20 cycles du sélecteur, 300 masquages, la réduction dans la barre des tâches et la restauration des paramètres après réduction.
- Banc DSP hors ligne sur 60 s de données synthétiques, 1 440 échantillons de retard brut, reprise du filtrage sans perte ni répétition et aucune allocation gérée détectée dans la boucle mesurée.
- Les captures de progression utilisent un téléchargement simulé à 63 %. Une signature ou un paquet modifié doit échouer à la vérification. La première migration depuis 1.6.x passe par l’installeur.
- Pas de nouvelle qualification sur machine vierge, en appel ou avec microphone physique pour cette édition.

## Rendu des cadrans à 96 ppp

Banc Windows hors ligne `MicFilter.exe --bench-ui` depuis un dossier temporaire vide. Pour chaque thème, 60 changements de palier après un passage sur les six valeurs. Médianes en millisecondes de DrawToBitmap et mise à jour du niveau, sans capture micro ni présentation à l’écran. Les charges système peuvent varier entre les passages.

| Cadran | Avant | Après | Premier rendu après |
| --- | ---: | ---: | ---: |
| Orbit | 1,27 | 1,42 | 13,63 |
| Séraphine Satin | 40,47 | 1,34 | 25,22 |
| Vesper Rosé | 35,59 | 1,55 | 16,73 |
| Vesper Lame | 27,00 | 1,52 | 16,35 |

Les 24 PNG des cadrans ont conservé la même empreinte SHA-256. Ces temps ne représentent ni la latence audio ni le délai de lancement complet. Les autres échelles utilisent les originaux en double définition. Pour régénérer les décors optimisés après une retouche, exécuter `MicFilter.exe --bench-ui --regenerate` dans un dossier temporaire vide et recopier uniquement les 18 fichiers *-96.png dans assets/themes avant recompilation.

# Validation du 16 décembre 2026

**Édition 1.1.2 pour utilisateurs de VB-CABLE.** Windows 11 Professionnel x64, 12 processeurs logiques. Installeur local non signé de 72 873 324 octets, soit 38,3 % de moins que les 118 047 923 octets de Partage. SHA-256 DC6F8C327C1922F581C38654336B01B346A06E20D1A2DA9981E4DF89E938C645.

## Tests Windows réels

| Contrôle | Résultat |
| --- | --- |
| Mise en place | Première installation depuis l’ancien exécutable portable, avec préférences et VB-CABLE existants. Installation par utilisateur, sans redémarrage. Un premier appel de test a échoué avec un chemin de journal erroné. Le démarrage de secours a fonctionné. Un essai avec une instance ouverte a été bloqué par le mutex. |
| Mise à jour | Passage de 1.1.0 à 1.1.1 puis à 1.1.2. Chemin unique sous LocalAppData, un raccourci utilisateur, une entrée dans Applications installées et démarrage --tray actif. |
| Désinstallation | Exécutée en 1.1.1, puis réinstallation. Dossier de programme, raccourci, entrée de désinstallation et démarrage retirés. Fichiers du niveau, de la position et du micro identiques par SHA-256 après réinstallation. Préférence de démarrage restaurée. Ce cycle complet n’a pas été répété en 1.1.2. |
| Installation finale | Tous les fichiers de builds/publish ont la même empreinte dans l’installation. AppSource.zip identique. Recompilation hors ligne depuis une extraction distincte avec les dépendances et paquets locaux. RNNoise4.exe, RNNoise4.dll et rnnoise_mono.dll identiques bit à bit. |
| Instance et fermeture | tests/Live.ps1 contrôle la réception du premier paquet, la fenêtre initialement masquée, une seconde exécution, une notification de visibilité et le PID unique. Arrêt par --quit et relance masquée du binaire installé. L’outil de contrôle du bureau ne détectait pas la fenêtre sans barre de tâches. La mesure repose sur les événements du processus. |
| Micro | Sonde tests/Probe pendant six secondes en 1.1.2, 288 960 échantillons sur FIFINE et 288 480 sur RNNoise (VB-Audio Virtual Cable). Crêtes respectives −46,2 et −48,9 dBFS. 31 et 4 blocs de 10 ms au-dessus de −60 dBFS RMS. Aucun fichier audio. Présence de flux vérifiée, sans preuve d’intelligibilité ni corrélation suffisante pour mesurer le délai. |
| Périphériques | 24 entrées et sorties actives comparées avec tests/Dsp --devices. Noms identiques sur les deux méthodes. Aucun changement de périphérique par défaut effectué par le programme. |

## Automatisation et simulations

Le test Windows utilise de vrais contrôles WinForms invisibles avec des événements injectés par code. Il ne reproduit pas chaque comportement du shell ni une manipulation manuelle. Les listes d’aperçu dans [le panneau](apercus/panel.png), [les micros](apercus/devices.png) et [le menu](apercus/tray.png) sont illustratives.

- Six dosages et délai mesurés sur bruit et impulsion. Voir [Audio](Audio.md).
- Premier clic, glissement dans les deux sens, sauvegarde, arrêt de l’animation et masquage. Vingt cycles du sélecteur avec fermeture extérieure simulée. Quatre cents cycles de fenêtre sans minimisation. Restauration et position hors écran simulée. Correction de deux échecs initiaux, minuterie active et taille modifiée au retour.
- Ouverture du menu réel et activation programmée des commandes avec une préférence de démarrage en mémoire. Le réglage Run est vérifié séparément via installation et désinstallation. [Journal](mesures/1.1.2-autotest.txt).
- Prototype USB compilé séparément et 17 tests Go en mémoire, aucun périphérique installé. La variante C# UsbLab compile. Voir [Pilotes](Pilotes.md).

## À qualifier avant diffusion publique

Aucune VM de qualification accessible. Pas de test sur Windows 10, installation vierge sans runtime ni VB-CABLE, pilote autonome, reprise après panne forcée, droits particuliers ou SmartScreen. Aucun test de redémarrage réel. Pas de branchement USB physique, veille, écran détaché, DPI mixte réel, clic de souris réel sur l’icône cachée, ni ouverture dans le concepteur Visual Studio. Pas de session Discord, OBS, VoiceMeeter, navigateur, jeu ou essai de plusieurs heures. Aucun engagement sur l’absence de fuite ou la qualité face à NVIDIA Broadcast. Les voix éloignées peuvent rester audibles.

Avant une sortie, tester un même corpus consenti en écoute à l’aveugle, comparer les débuts et fins de mots, les chuchotements, les vibrations, les frappes et le bruit en présence de parole. Mesurer la latence par corrélation de stimuli dans une installation isolée. Ne pas injecter ce test dans une session vocale active.
