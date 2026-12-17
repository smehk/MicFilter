# Installation avec MicFilter 1.6.0

L’installeur embarque les fichiers vérifiés du pilote. La construction télécharge le [paquet amont](https://github.com/vadimgrn/usbip-win2/releases/tag/v.0.9.8.1) uniquement si le cache est absent. Le programme tiers n’est ni lancé ni livré. Chaque fichier est comparé à son empreinte et les signatures Microsoft des catalogues et fichiers système sont vérifiées à la compilation.

L’assistant contrôle les six ressources et les deux fichiers système déjà installés. En leur absence, l’installation interactive demande l’élévation de Controller.exe pour ajouter le contrôleur. L’installation silencieuse refuse d’ajouter un pilote. Une version incompatible ou une installation partielle peut bloquer la procédure. Aucune protection ne doit être désactivée. Le filtre cible USB\\ROOT_HUB30 et peut affecter d’autres concentrateurs USB. Aucun redémarrage n’est imposé.

La désinstallation laisse le contrôleur partagé en place. Un échec de la copie de l’application après installation du pilote peut également le laisser en place. Les codes 4, 5 et 6 indiquent respectivement un conflit, un échec et un retour arrière incomplet. Ne pas supprimer les périphériques USB ou les pilotes existants au hasard.

L’installation complète sur un PC dépourvu de contrôleur et le retour arrière sur erreur restent à valider. Les essais ci-dessous concernent le prototype qui a précédé ce nouvel assistant.

# MicFilter Direct · contrôle du 17 décembre 2026

Le [paquet officiel 0.9.8.1 x64](https://github.com/vadimgrn/usbip-win2/releases/tag/v.0.9.8.1) correspond au SHA-256 attendu. Sa signature Authenticode Cloudyne Systems est valide. L’[alerte 214](https://github.com/vadimgrn/usbip-win2/issues/214) concerne l’installeur. [Le rapport du 15 décembre](https://www.virustotal.com/gui/file/38cad6d4432b52d5bb9409d9ad03b72fdffc4ada4cd3a48fbeca1a2752a8518a) contient une détection sur 69 moteurs. L’installeur n’a pas été exécuté. Les rapports publics ont été consultés par empreinte, sans envoi de fichiers.

## Périmètre retenu

Extraction statique de deux paquets INF, SYS et CAT. [Filtre](https://www.virustotal.com/gui/file/b93a5fc3c23d56f9b49634742374e32f269e53f764caa2d5fcb43e3259f7eced) et [contrôleur](https://www.virustotal.com/gui/file/abd4fc43dce40e027e4acc884cbfe92433e026206f6565c5ee5284a39441169a) ont chacun un rapport du 24 octobre 2026 avec 68 moteurs sans détection et 3 sans prise en charge. Les deux SYS et leurs catalogues portent des signatures Microsoft. Les quatre contrôles SignTool /kp sur INF et SYS ont réussi. Microsoft Defender n’a trouvé aucune menace dans les six fichiers isolés. Ces contrôles ne garantissent ni innocuité absolue ni stabilité. Le [signalement 208](https://github.com/vadimgrn/usbip-win2/issues/208) décrit des plantages sur une autre pile HID. La responsabilité du contrôleur reste incertaine.

## Fonctionnement du laboratoire

- Verify-UsbTransport.ps1 avec l’option Stage ne conserve que les six composants vérifiés dans builds/usb-research/verified. Aucun installateur tiers exécuté.
- Stage-Controller.ps1 sans argument effectue un contrôle à blanc. Le mode Install exige une autorisation spécifique pour l’ordinateur et l’élévation Windows. Il vérifie les empreintes et signatures, refuse un transport existant et utilise [PnPUtil](https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/pnputil-command-syntax) et SetupAPI. Il ne demande ni redémarrage ni réinstallation immédiate des concentrateurs physiques. Le filtre cible USB/ROOT_HUB30, une installation peut donc concerner d’autres concentrateurs lors de leur prochaine énumération. En cas d’échec, vérifier le retrait des éventuels composants ajoutés avant de recommencer.
- L’option --windows-synthetic de DirectMic utilise directement [l’interface du contrôleur](https://github.com/vadimgrn/usbip-win2/blob/v.0.9.8.1/include/usbip/vhci.h), sur 127.0.0.1 et un port temporaire. Le test recherche une nouvelle entrée MicFilter, compare les rôles audio par défaut et tente le retrait du port ouvert. Aucun microphone physique utilisé. Aucun composant ajouté au produit VB-CABLE.
- Le premier appel à l’élévation a renvoyé « opération annulée ». Après cette tentative, ni le service du contrôleur ni celui du filtre n’étaient présents. Le test du flux USB en mémoire et sur la boucle locale ne constitue pas une validation du pilote Windows.

## Essais réels du 17 décembre à partir de 04 h 07

Exception autorisée pour ce PC et ces essais synthétiques. Windows 11 Professionnel x64 build 26300, intégrité mémoire active. Aucun redémarrage, aucune modification de protection ni écriture dans les préférences audio. Pas de capture du microphone physique.

1. Le premier essai après consentement UAC a enregistré les paquets sans associer le périphérique. Le script a supprimé le nœud et les deux paquets. L’association ciblée par PnPUtil /install pour le seul INF UDE après création du nœud a résolu ce problème.
2. Les services usbip2_filter et usbip2_ude sont actifs en démarrage manuel. Le contrôleur « USBip 3.X Emulated Host Controller » est à l’état OK. Sur cette installation uniquement, le filtre correspond à oem132.inf et le contrôleur à oem133.inf. Les deux empreintes INF correspondent aux sources signées. Ne jamais réutiliser les numéros OEM comme identifiants sur un autre PC.
3. La première détection de « MicFilter (MicFilter) » a fait basculer automatiquement les rôles de capture Windows. Le test strict s’est interrompu et le micro a été retiré. Après accord explicite pour cette sélection temporaire, les deux essais suivants ont confirmé le changement des trois rôles Console, Multimédia et Communications en entrée uniquement. L’option de test --allow-temporary-selection permet ce changement dû à Windows uniquement vers MicFilter. Elle n’écrit aucun réglage.
4. Signal synthétique traité par le moteur et transmis à Windows par USB/IP, puis capturé via WASAPI sur la nouvelle entrée. À 0 %, 32 tonalités reconnues sur 32. À 80 %, 32 sur 32, 184 320 trames captées et RMS 0,032327. Chaque essai réussi a vérifié le retrait de l’entrée et l’identité des six périphériques par défaut avant et après. Le contrôle final a trouvé zéro entrée MicFilter active. Les pilotes restent sur le PC.
5. Ces tests courts confirment le trajet réel sous Windows. Ils ne qualifient ni la confidentialité intersession ni la tenue en charge ou après veille. Aucun essai vocal, Discord, OBS ou jeu. Le passage automatique de Windows sur cette entrée doit être traité avant activation grand public. L’édition standard 1.5.0 conserve VB-CABLE.
