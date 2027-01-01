# Historique

## 2.0.0 · Réécriture en Rust

- MicFilter est réécrit en Rust. Même fenêtre, mêmes thèmes, mêmes réglages ; l’application passe de 128 à 13 Mo et ne demande plus .NET. La mise à niveau retire les anciens fichiers.
- Réduction du bruit plus forte : le seuil de détection de la voix passe de 0,50 à 0,95. Les bruits entre les mots sont mieux coupés. La voix d’une personne proche reste audible.
- Sur Vesper Déchue et Séraphine Lame, chaque aile pivote à l’épaule, les plumes frémissent séparément et l’auréole flotte à part.

## 1.8.0 · Six apparences

- Vesper Déchue et Séraphine Lame ajoutent deux commandes verticales avec ailes animées et coulées rouges.
- La galerie affiche les six aperçus sur trois rangées. L’installation manuelle indique les étapes réelles de vérification, de copie et de configuration.
- MicFilter affiche la progression du téléchargement et de la vérification dans sa propre fenêtre. Le remplacement des fichiers se fait silencieusement après la fermeture du moteur audio.

## 1.7.1 · Animations natives

- Vesper Rosé et Vesper Lame retrouvent une jauge continue. Le liquide oscille puis se stabilise, la goutte reste suspendue et les reflets suivent le métal.
- Séraphine Satin retrouve ses ailes mobiles, les reflets du halo et le nœud qui accompagne le geste. La dentelle est alignée sur les bords de la fenêtre.
- Les animations décoratives s’arrêtent dans les paramètres et lorsque la fenêtre est masquée ou réduite. Le vumètre mesure toujours le signal de sortie. Le moteur audio reste inchangé.

## 1.7.0 · Apparences et mises à jour

- Orbit, Séraphine Satin, Vesper Rosé et Vesper Lame dans l’installeur et dans les paramètres. Le thème est mémorisé pour chaque compte Windows.
- Vérification à chaque lancement de la version installée, désactivable dans les paramètres. Les versions antérieures nécessitent une dernière installation manuelle.
- Téléchargement en arrière-plan, manifeste signé RSA-PSS, contrôle SHA-256, installation et relance automatique. Le micro virtuel est brièvement déconnecté pendant la relance. Aucun ajout de pilote en mode automatique.
- Aucun changement du traitement audio depuis la 1.6.1.

## 1.6.1 · Réduction renforcée

- Atténuation supplémentaire des résidus déjà réduits par RNNoise, jusqu’à 15 % d’amplitude à 100 %. Progression sur les cinq paliers actifs et signal brut inchangé à 0 %.
- Comparatif reproductible sur voix et ventilateur synthétiques dans [la documentation audio](docs/Audio.md). Le pilote et l’interface restent identiques à la version 1.6.0.

## 1.6.0 · Première préversion publique

- MicFilter-Setup.exe contient les prérequis audio, le runtime et les six fichiers vérifiés du pilote USB x64, avec leur licence.
- L’assistant demande les droits administrateur uniquement pour un nouveau contrôleur. Un pilote compatible déjà installé est conservé.
- La validation d’une installation complète sur PC vierge reste à effectuer.

## 1.5.9 · Assistant Windows

- La mascotte tape au clavier et cligne de l’œil. La pupille du petit micro suit le pointeur.
- L’aperçu Orbit précède le contrôle du pilote USB et la progression réelle de l’installation locale.
- L’assistant distingue une première installation, une mise à jour et une réparation. L’apparence peut être sélectionnée sans réinstaller le programme.
- Le README présente le trajet du son, les commandes et les prérequis de l’édition Direct.

## 1.5.8 · Fenêtre au premier plan

- MicFilter reste au-dessus des fenêtres ordinaires et conserve les boutons Réduire et Masquer.
- Les commandes de la fenêtre, du test vocal et des menus se pilotent à la souris. La molette règle le cadran.

## 1.5.7 · Écoute et sélecteur de micro

- Avant et Après acceptent VoiceMeeter Input comme sortie multimédia par défaut. Les exclusions des micros en entrée restent inchangées.
- Le sélecteur reprend le pictogramme et le trait du menu déroulant.

## 1.5.6 · Barre des tâches

- Le bouton Réduire laisse MicFilter dans la barre des tâches. La croix conserve le masquage dans la zone de notification. Le traitement audio continue dans les deux cas.

## 1.5.5 · Mascotte

- Coque noire sans liseré blanc, reflets gris et pied ivoire dans Orbit et les icônes Windows.

## 1.5.4 · Sortie du micro et pupille

- Le cadran indique uniquement le niveau de sortie du mode actif. Les bruits supprimés ne prolongent plus l’arc.
- La pupille suit le pointeur en douceur dans un œil fixe, sans clignement.

## 1.5.3 · Niveau sonore et regard

- L’arc intérieur compare les crêtes brutes et filtrées alignées à 30 ms. La fenêtre masquée suspend les mesures et le suivi du pointeur.
- L’œil suit le curseur dans les quatre directions, même hors de la fenêtre. La course verticale reste réduite et le corps du micro reste fixe.

## 1.5.1 · Direct

- Microphone USB mono à 48 kHz dans le processus MicFilter, sans VB-CABLE. Contrôleur usbip-win2 signé préinstallé requis.
- Vérification des empreintes des pilotes, du processus système et de l’identifiant de session.
- Le passage automatique sur cette entrée dépend de Windows. Le paquet local ne contient aucun pilote.

## 1.5.0 · Édition locale VB-CABLE

- Accueil illustré et choix de l’apparence Orbit avant la confirmation d’installation.
- Les contrôles USB/IP sur signal synthétique sont séparés du produit. Aucun pilote ajouté.

## 1.4.0 · Orbit

- Nouvelle interface graphite et ivoire avec le micro à œil. Cadran réglable par clic, glissement, molette et clavier.
- Le pourcentage suit visuellement le cadran. Les changements audio sont transmis immédiatement au moteur existant.
- Transitions courtes dans les listes, les paramètres et Son brut. Arrêt au masquage et respect des animations Windows.
- Sept aperçus localisés dans l’assistant. Cette édition utilise toujours VB-CABLE.

## 1.3.0 · MicFilter · édition locale VB-CABLE

- Nouveau nom MicFilter et thème unique Pixel 01 avec icône de microphone, œil animé et lettrage en pixels.
- Interface en français, anglais, espagnol, allemand, italien, portugais et turc.
- Essai de cinq secondes intégré aux paramètres. Écoute comparative en mémoire sur la sortie multimédia par défaut, possible sans VB-CABLE.
- À 0 %, le signal brut contourne le traitement VST et conserve 30 ms d’alignement. Le filtrage reprend progressivement.
- Préférences historiques conservées. Application Windows x64 avec .NET 10 intégré. La transmission aux logiciels vocaux dépend toujours de VB-CABLE installé séparément.

## 1.2.0 · Hushfin · candidat local

- Nouvelle identité Hushfin, icône multirésolution et nom de produit indépendant du moteur.
- Édition VB-CABLE. Tests Windows automatisés réussis. Migration de la version installée à qualifier avant diffusion.
- Le rapport de performances 1.1.2 reste une référence historique.

## 1.1.2 · 16 décembre 2026

- Accès direct et cache des noms audio avec invalidation sur notification. Comparaison sur 24 périphériques.
- Tests du menu, du premier paquet, des performances Windows et de la reconstruction depuis les sources livrées.

## 1.1.1 · interne

- Runtime Windows .NET 10.0.16 x64 embarqué. Sources associées et installeur Inno Setup par utilisateur.
- Initialisation du panneau à la demande, protection contre les animations masquées et mémorisation du démarrage automatique.
- État actif après réception effective du premier paquet audio. Contrôle de l’instance unique et tests de mise à jour.

## 1.1.0 · interne

- Migration depuis les prototypes, sélection générique, événements WASAPI, réinitialisation du VST par session et dosage progressif.
- Filtre Werman mono, seuil vocal ajusté et comparaison avec les anciens réglages.
- Curseur natif, gestion du DPI et nouvelle icône. Suppression du renommage automatique de VB-CABLE.
- Premier installeur local avec sources, sans pilote. Prototype USB séparé.
