> Mise à jour du 17 décembre 2026. Voir [la vérification des signatures](Pilotes-2026-12-17.md) et [les alternatives](Recherche-autonome.md). Le prototype s’appelle désormais MicFilter. Les résultats historiques ci-dessous concernent les essais antérieurs.

# Microphone virtuel Windows • enquête du 16 décembre 2026

**Décision de distribution.** Aucun pilote intégré à cette version. Conserver le câble déjà installé pour l’usage personnel. La voie gratuite qui mérite un essai en VM est un périphérique USB Audio émulé localement. L’autre voie est de faire certifier un pilote dédié avec un partenaire. Il serait prématuré de déclarer impossible une solution gratuite.

## VirtualDrivers

La dernière [release publiée](https://github.com/VirtualDrivers/Virtual-Audio-Driver/releases/tag/25.7.14) trouvée est la 25.7.14. Le SHA-256 du fichier local vad-check.zip correspond à la [métadonnée GitHub](https://api.github.com/repos/VirtualDrivers/Virtual-Audio-Driver/releases/latest). Le [dépôt](https://github.com/VirtualDrivers/Virtual-Audio-Driver) annonce MIT, ce qui autorise la redistribution sous conservation des notices. Trois problèmes indépendants subsistent.

* Le fichier INF téléchargé cible `NTamd64.10.0...22000` pour `ROOT\VirtualAudioDriver`. Ce paquet exclut les builds Windows 10 grand public. Il nomme la capture « Virtual Mic Driver by MTT ». Toute retouche du fichier annule la [signature du paquet](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/catalog-files). Le nom convivial changé par un utilisateur ne garantit aucune identité stable après réinstallation.
* Sur cet hôte, Get-AuthenticodeSignature indique Valid et SignPath Foundation pour SYS et CAT. Le [ticket 15](https://github.com/VirtualDrivers/Virtual-Audio-Driver/issues/15) documente le code 52 et le blocage de l’attestation. Le README demande encore le mode test. Aucun essai de chargement, avec ou sans Secure Boot et HVCI.
* Le [ticket 5](https://github.com/VirtualDrivers/Virtual-Audio-Driver/issues/5) signale une tonalité au lieu du retour audio. Le dépôt propose les transports personnalisés sur devis. La présence des deux périphériques ne prouve donc ni la transmission ni une latence acceptable.

| Fichier | SHA-256 local |
| --- | --- |
| vad-check.zip | dd10560994de65a7e587fb8b93c0d7e9838292d9c3566a0976c2786d727292bd |
| virtualaudiodriver.cat | f741cf334fadc0d3d6532b40500375d940dc39be3e0d7c4b9701818ed848f9dd |
| VirtualAudioDriver.sys | 646317270884b1052219a1f97c9d455f07dc7ff92beaecf9b79bcbbb855dde7a |

Sur les 79 [forks visibles via l’API](https://api.github.com/repos/VirtualDrivers/Virtual-Audio-Driver/forks?per_page=100), 15 avaient une date de push postérieure à leur création. Filtrage des README de ces 15 par mentions de signature, 9 signalent le mode test, 5 sans mention concluante, 1 inaccessible. Exemples examinés, [DestinyObs](https://github.com/DestinyObs/Virtual-Audio-Cable), [RasaMic](https://github.com/SudoScraTchY/rasamic-windows-driver) et [AudioNT](https://github.com/Juliusxyz/AudioNT-Virtual-Audio-Driver). Ce dernier prévoit une entrée mono float 48 kHz mais reste réservé à une VM. Ce tri ne constitue pas un audit de chaque binaire.

## Prototype réalisé dans src/VirtualDriver/UsbLab

Adaptation des seules bibliothèques internes de [Virtual Cables, révision 8a819c2](https://github.com/tarekwasfy01/Virtual-Cables/tree/8a819c29971d30a73955178ac8a3aac00b1a5230/src/internal) sous BSD-2-Clause. Notices conservées avec le code, licence Go BSD à joindre en cas de diffusion d’un binaire. Le programme créé pour le laboratoire expose un câble USB Audio Class 1 via USB/IP exclusivement sur 127.0.0.1, port 3240. Il refuse un second import simultané, vide le tampon à la déconnexion et déclare Hushfin dans le descripteur produit. Il ne lance aucun installateur, n’attache aucun périphérique et ne touche pas aux défauts audio. Le paramètre de lancement est une précaution, sans détection de VM. Aucune inclusion dans le démarrage ou le setup.

Le trajet visé passe du rendu WASAPI vers le terminal USB de lecture, puis via une file PCM 16 bits stéréo 48 kHz vers le terminal de capture du même périphérique. La capacité de 20 ms borne la file interne. Elle ne mesure ni le délai total ni les réveils du processeur. Les descripteurs ont un VID expérimental 0xFFFF, à résoudre avant diffusion. Le nom Windows exact reste à vérifier. Le protocole TCP local ne garantit pas l’identité du premier client. Pour la production, sécuriser l’accès interprocessus, borner les ressources, vérifier l’absence de fuite audio intersession et exclure ce périphérique des entrées du moteur. Ne pas envoyer de vraie voix au prototype avant ces contrôles.

**Vérification hors ligne sous Windows.** Go 1.27.5 x64 officiel, archive contrôlée par SHA-256. Dans le dossier du prototype, exécuter `go test -v ./...` puis `go build -trimpath -o UsbLab.exe .`. Le poste a nécessité une copie temporaire pour permettre à Go d’écrire son cache. Compilation réussie et 17 tests réussis dont TestCable, qui compare 6 000 blocs synthétiques de 10 ms en mémoire et contrôle le silence en sous-alimentation. Les 60 secondes représentées ne sont pas un essai chronométré. Aucun flux Hushfin réel ni essai de pile USB Windows. Aucun hyperviseur exploitable identifié aux emplacements usuels de Hyper-V, VMware Workstation ou VirtualBox.

Le transport tiers [usbip-win2](https://github.com/vadimgrn/usbip-win2) annonce Windows 10 x64 1903 et ultérieur, Windows 11 ARM64 et des pilotes WHLK ou attestés selon la version. Licence BSD-2-Clause, conserver les notices et vérifier les composants embarqués du paquet avant diffusion. La [0.9.8.1](https://github.com/vadimgrn/usbip-win2/releases/tag/v.0.9.8.1) renvoie vers un rapport Microsoft mais avertit de régressions possibles. SHA-256 de USBip-0.9.8.1-x64.exe conforme à GitHub, `38cad6d4432b52d5bb9409d9ad03b72fdffc4ada4cd3a48fbeca1a2752a8518a`, signature Authenticode valide Cloudyne Systems (Scheibling Consulting AB). Une décompression statique du bloc LZMA2 Inno 7 a permis de vérifier les pilotes sans lancer ce paquet.

### Vérification statique de USBip 0.9.8.1 x64

Les deux catalogues CAT et les deux pilotes SYS portent une signature Authenticode valide Microsoft Windows Hardware Compatibility Publisher. La chaîne du catalogue UDE passe par Microsoft Windows Third Party Component CA 2012 et Microsoft Root Certificate Authority 2010. Les quatre contrôles de correspondance au catalogue par [SignTool en politique noyau](https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/signtool) ont réussi lors de deux passages, dont celui du script fourni. Les INF déclarent DriverVer 09/22/2026,12.1.30.403.

| Composant | Build x64 minimal d’après INF | INF vérifié /kp /c | SYS vérifié /kp /c |
| --- | --- | --- | --- |
| usbip2_filter | 18362 | oui | oui |
| usbip2_ude | 17763 | oui | oui |

Pour reproduire ces contrôles depuis la racine sous PowerShell 7 avec Python 3 et [Microsoft.Windows.SDK.BuildTools 10.0.26100.9457](https://www.nuget.org/packages/Microsoft.Windows.SDK.BuildTools/10.0.26100.9457), fournir les chemins du paquet officiel et de signtool.exe x64. Le script refuse tout autre SHA-256 et supprime les six fichiers extraits après examen.

```powershell
./src/VirtualDriver/Verify-UsbTransport.ps1 -Installer ./builds/usb-research/transport.exe -SignTool (Get-ChildItem ./builds/usb-research/SDK -Recurse -Filter signtool.exe | Select-Object -First 1).FullName
```

**Limite.** La signature en politique noyau est vérifiée hors installation. Le chargement effectif, Secure Boot, HVCI, l’étendue de certification WHCP, la stabilité des autres périphériques USB et la désinstallation restent à vérifier. Le pilote de transport seul ne crée aucun micro RNNoise. Ne pas livrer ce paquet avec la version grand public.

### Recette exclusivement en VM isolée

1. Préparer des instantanés Windows 10 22H2 x64 et Windows 11 x64 à jour, réseau externe coupé, Secure Boot et intégrité mémoire déjà actifs. Relever les périphériques, valeurs par défaut et pilotes initiaux. Arrêter si les protections sont absentes.
2. Obtenir le rapport de certification du paquet exact et contrôler la chaîne Microsoft des catalogues et leur correspondance aux SYS avec SignTool en politique noyau. Si les preuves sont insuffisantes, suspendre le test. Ne jamais modifier les protections.
3. Après qualification du transport, installer uniquement dans la VM jetable. Vérifier les journaux CodeIntegrity et PnP. Utiliser `UsbLab.exe --isolated-vm` et le client du transport pour attacher uniquement le bus 1-1 sur 127.0.0.1. Vérifier le nom et les deux formats. Si un défaut audio a changé, rejeter ce parcours.
4. Envoyer des impulsions synthétiques au rendu et capturer l’entrée en parallèle. Corréler les signaux pour mesurer délai médian et p95, reprises de tampon, dérive sur plusieurs heures et charge. Rejouer avec le moteur, puis avec plusieurs consommateurs. Tester veille, reprise, retrait, reconnexion, mise à jour et panne du processus.
5. Détacher le seul port créé, fermer le prototype, désinstaller le transport avec son désinstalleur uniquement si absent avant l’essai. Comparer l’inventaire initial, vérifier que les autres périphériques USB fonctionnent, restaurer l’instantané. Aucune de ces étapes VM n’a été réalisée.

## Autres voies

* [SysVAD Microsoft](https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/sysvad-virtual-audio-device-driver-sample/) est une base WDM WaveRT à adapter. [MicyWMD](https://github.com/Mithronn/MicyWMD) illustre l’injection par IOCTL. Un pilote de capture dédié éviterait le deuxième périphérique de rendu et le transport TCP. Il faut financer ou parrainer sa qualification.
* Microsoft distingue la [signature noyau](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/driver-signing), l’[attestation pour essais et le parcours WHCP](https://learn.microsoft.com/en-us/windows-hardware/drivers/dashboard/driver-signing-offerings), le [certificat EV associé au compte](https://learn.microsoft.com/en-us/windows-hardware/drivers/dashboard/code-signing-reqs) et les [tests HVCI](https://learn.microsoft.com/en-us/windows-hardware/drivers/driversecurity/implement-hvci-compatible-code). [OSSign](https://github.com/OSSign), partenaire de usbip-win2, est une piste concrète pour parrainer un pilote libre. Aucune gratuité ni acceptation garantie pour RNNoise. [SignPath Foundation](https://signpath.org/) peut aider pour l’application, sans remplacer WHCP.
* La licence du fichier local Pilote/readme.txt autorise la copie intacte de [VB-CABLE](https://vb-audio.com/Cable/) et interdit l’intégration dans un autre processus d’installation sans accord de l’auteur. Demander un accord écrit de distribution serait une autre voie, sans garantie de gratuité ni d’ouverture du code. Aucune démarche externe engagée.
