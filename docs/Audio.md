# Chaîne audio de MicFilter 1.6.1

## Renfort progressif

Le moteur compare l’énergie de la sortie filtrée à celle du son brut aligné par fenêtres de 96 échantillons maximum. Il soustrait la part brute du mélange pour estimer la sortie RNNoise pondérée. Quand le rapport des énergies passe de 45 % à 20 %, le renfort augmente linéairement jusqu’à son plafond. Celui-ci vaut 3, 6, 9, 12 et 15 % de l’amplitude résiduelle aux réglages 20, 40, 60, 80 et 100 %. La transition sur toute la plage prend 10 ms à l’atténuation et 2 ms au retour, sans ajouter de tampon. Aucun changement du seuil VAD. Définir la variable de processus `MICFILTER_DSP_160=1` avant le lancement pour retrouver le traitement 1.6.0.

Essai Windows hors ligne avec `dotnet run --project tests/Dsp -c Release -- --residual`. Voix synthétique SAPI, ventilateur simulé, comparaison sur le même signal de 20 à 170 ms après la phrase. À 100 %, le niveau RMS résiduel baisse de 13,85 % après la phrase normale et de 15 % après la phrase à −20 dB. Sur les premières 50 ms de la phrase faible, le RMS baisse de 1,73 % à 100 %. Aucune trame de parole de 10 ms supplémentaire entièrement muette sur ces deux essais. Ces résultats dépendent de la voix installée et ne mesurent ni l’intelligibilité ni les bruits réels du clavier.

## Signal transmis

L’édition Direct capture l’entrée physique avec WASAPI à 48 kHz et filtre sur le processeur. Le périphérique USB virtuel lit le premier des deux canaux identiques de la file interne et fournit du PCM mono 16 bits à 48 kHz. Seul le processus système est accepté sur la boucle locale. La liaison USB est maintenue pendant les changements de microphone physique.

De 20 à 100 %, le module mono Werman 1.22 reçoit le même signal sur les deux broches d’entrée de son interface VST x64. MicFilter utilise sa première sortie. Le module aligne déjà les signaux brut et filtré. Deux blocs de retard RNNoise et un bloc tampon totalisent **1 440 échantillons, soit 30 ms avant le transport**. La capture, la restitution et l’application vocale ajoutent leurs propres délais. La file de sortie est vidée au-delà de 130 ms pour limiter la dérive, ce qui peut provoquer une coupure sous forte charge.

**À 0 %, le moteur transmet le signal brut.** Il ne soumet aucun bloc audio au VST et ne lance pas le détecteur adaptatif. Un tampon circulaire maintient les 1 440 échantillons d’alignement. Lors de la réactivation, MicFilter alimente à nouveau le module, écarte sa sortie pendant les 1 440 premiers échantillons et conserve le son brut retardé pendant cette phase. Le dosage remonte ensuite progressivement. Le module reste chargé en mémoire.

## Paramètres

Dans `PluginSource.zip`, voir `src/juce_plugin/RnNoiseAudioProcessor.cpp` et `src/common/src/RnNoiseCommonPlugin.cpp`. Les paramètres 0 à 3 contrôlent respectivement le seuil de détection vocale, le maintien, l’anticipation et le dosage du filtre.

Le maintien reste à 200 ms. L'anticipation est nulle. Le seuil passe de 0,68 à 0,50 pour limiter les fermetures sur signaux faibles. Entre niveaux filtrés, le mix progresse par pas de 2 points au plus toutes les 2 ms pendant les transitions en blocs usuels de 480 échantillons. Les paquets de taille différente modulent la taille du pas. Le chemin flottant mono à 48 kHz évite l'interpolation historique qui retardait d'un échantillon. La sortie est bornée à ±1 et les valeurs non finies sont neutralisées. Aucun gain automatique, passe-haut ou second détecteur n'a été ajouté. Cette borne de dernier recours ne corrige pas un micro déjà saturé.

Pour comparer, quitter toute instance, lancer depuis PowerShell avec la variable de processus $env:RNNOISE_LEGACY_DSP = '1'. Elle restaure seuil, rampe par paquet et interpolation antérieurs. Le VST reste mono et la borne de sortie reste active. La sauvegarde du binaire historique permet une comparaison stricte.

## Mesures historiques du 16 décembre 2026 sur données hors ligne

- Windows x64, .NET 8 Release. Conversion FFmpeg en mono flottant 48 kHz des extraits Ogg fournis avec JUCE dans external/JUCE/examples/Assets/Purchases, concaténés par nom. Ces extraits ne constituent pas un corpus de parole annoté.
- Comparaison à paramètres historiques identiques. Pour 2 438 blocs complets de 480 échantillons par niveau, les sorties du premier canal dupliqué sont identiques octet par octet à chacun des six niveaux. Chronométrage total des six passages, copie et lecture de file comprises, 2 261 ms en stéréo et 1 183 ms en mono, soit environ 48 % de temps en moins sur cet essai unique. Aucune déduction directe sur la charge globale du PC.
- Même séquence avec un bruit uniforme ±0,0005 (Random, graine 1). Parmi les blocs dont le signal de référence retardé a une puissance moyenne supérieure à 0,00001 fois le gain au carré, le nombre de blocs entièrement muets à 100 % passe de 176 à 172 au niveau d'origine et de 173 à 163 avec un gain de 0,01. Le bruit seul donne une énergie nulle aux deux seuils. À 0,35, les comptes tombent à 162 et 152, avec un risque d'ouverture sur davantage de sons parasites. Le choix intermédiaire reste à confirmer à l'écoute, particulièrement pour les conversations lointaines et le clavier.
- Un premier essai isolé de la boucle finale, 60 s synthétiques et bascules 0/100 une fois par seconde, a pris 474 ms de temps écoulé, puis 421 ms avec le banc reproductible. Aucune allocation gérée observée sur le thread mesuré après une seconde de chauffe. Le test exclut les allocations natives, les pilotes et l'interface.

## Rejouer le contrôle synthétique avec .NET 10

Depuis la racine, exécuter `dotnet run --project tests/Dsp -c Release` sur Windows x64 avec le SDK .NET 10. Lors de la migration historique, le banc a traité 60 s en 499 ms, toujours sans allocation gérée observée. Le banc ne démarre ni périphérique ni interface. Il contrôle délai, égalité gauche/droite, bornes, RMS des six niveaux et allocations de la boucle. RMS observées dans l'ordre croissant des niveaux sur bruit uniforme ±0,025 après chauffe de 500 ms, arrondies à six décimales.

| Réduction | 0 % | 20 % | 40 % | 60 % | 80 % | 100 % |
|---|---:|---:|---:|---:|---:|---:|
| RMS | 0,014447 | 0,011557 | 0,008668 | 0,005779 | 0,002889 | 0 |

La réduction indique un dosage linéaire du mix. Aucune garantie d'atténuation identique sur la parole ou les bruits réels. Aucune comparaison d'écoute contrôlée avec Broadcast ou DeepFilterNet n'a été effectuée.

## Sensibilité expérimentale

La variable de processus `RNNOISE_ADAPTIVE=1` active un essai de sensibilité. Le réglage standard reste inchangé et le mode historique est prioritaire. L'algorithme suit le bruit de fond par trames de 10 ms. Deux trames consécutives de faible niveau dépassant deux fois la puissance de fond et de crête modérée abaissent le seuil de 0,50 à 0,25. Une temporisation de 100 ms limite les changements de seuil. Une forte crête ou une puissance élevée rétablit immédiatement le seuil standard. Une version sans borne basse du facteur de crête laissait passer un ronflement modulé et a été écartée.

Rejouer sur un fichier local flottant 32 bits little-endian, mono, 48 kHz, sans en-tête, avec `dotnet run --project tests/Dsp -c Release -- --compare extrait.raw`. Le banc compare les deux modes sur le même signal, sans microphone. Essai .NET 10 sur les 24,38 s d'extraits JUCE décrits ci-dessus, avec les mêmes critères de puissance. Le calcul reproduit les mélanges en double précision avant conversion finale en flottant, ce qui peut déplacer une décision de seuil par rapport au banc historique.

| Mesure à 100 % | Standard | Adaptatif |
|---|---:|---:|
| Trames entièrement coupées sur 2 200 trames actives au niveau d'origine | 173 | 173 |
| Trames entièrement coupées après atténuation de 40 dB | 163 | 132 |
| Somme des carrés en sortie sur bruit uniforme | 0 | 0 |
| Somme des carrés sur bruit avec impulsions décroissantes | 0,001342 | 0,001342 |
| Somme des carrés sur bruit avec ronflement modulé | 0 | 0 |

Les trames récupérées ont très peu d'énergie. Le gain d'intelligibilité n'est pas établi et les trois bruits synthétiques ont servi au réglage. Une comparaison indépendante sur des voix et claviers réels reste nécessaire. Le banc de 60 secondes a pris 464 ms avec l'option active et aucune allocation gérée détectée dans la boucle.

## Cadran

Le cadran visible mesure la sortie stéréo double mono juste avant la file audio. Les deux extrêmes du premier canal sont arrondis comme en PCM16 USB. Le maximum absolu est échangé sans verrou toutes les 33 ms environ. L’arc couvre −60 à 0 dBFS avec attaque immédiate et descente de 3,8 échelles par seconde. Ce seuil est purement visuel. Le micro reste inchangé. La mesure reste disponible sans client et précède les éventuelles pertes de transport, les réglages Windows et la détection vocale des applications.
