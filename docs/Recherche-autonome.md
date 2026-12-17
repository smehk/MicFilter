# MicFilter • recherche complémentaire du 17 décembre 2026

**Meilleure piste pour une VM isolée** — [network-audio/usbip-audio](https://github.com/network-audio/usbip-audio), bibliothèque Rust sous MIT, utilise [usbip-win2 0.9.8.1](https://github.com/vadimgrn/usbip-win2/releases/tag/v.0.9.8.1) sous BSD-2-Clause et le pilote audio USB de Windows. Aucun pilote audio directement substituable à VB-CABLE avec toutes les garanties demandées n’a été identifié.

## Ce qui a été vérifié

Le [test Windows de l’auteur](https://github.com/network-audio/usbip-audio/actions/runs/42325886355/job/128260954571) a réussi pour la révision `58032ab0`. Son [workflow](https://github.com/network-audio/usbip-audio/blob/58032ab0664ffec1d0c178f40a3a69359c21f597/.github/workflows/ci.yml) utilise exactement le SHA-256 du transport dont [les deux SYS et deux INF ont passé SignTool sur notre poste](Pilotes-2026-12-17.md). La [sonde WASAPI](https://github.com/network-audio/usbip-audio/blob/58032ab0664ffec1d0c178f40a3a69359c21f597/examples/uac2_probe.rs) teste des périphériques duplex sur un agent Windows Server 2025. Il s’agit d’un résultat tiers. Son réglage forcé des permissions micro est exclu de MicFilter.

Le [code UAC2](https://github.com/network-audio/usbip-audio/blob/58032ab0664ffec1d0c178f40a3a69359c21f597/src/uac2.rs) permet de demander zéro canal de lecture, de nommer l’entrée et de remplir les trames par `Uac2Streams::capture` en échantillons i32. Une liaison native pourrait fournir directement le mono traité à 48 kHz, sans second périphérique visible de lecture. C’est un avantage potentiel sur [Virtual Cables](https://github.com/tarekwasfy01/Virtual-Cables), qui relie lecture et capture. Aucune intégration C# ni qualification de cette configuration n’a eu lieu.

Le premier essai sur Windows 10 et 11 devra tester un micro seul alimenté par des impulsions synthétiques, avec les protections actives. Contrôler le nom, le débit, la dérive, le délai, les périphériques par défaut, l’accès intersession au transport local et la désinstallation. Vérifier les droits sur les identifiants USB et les notices des composants tiers. Ne pas inclure ce prototype dans l’installeur avant qualification.

## Autres candidats et partenariats

| Candidat | Résultat de l’examen des sources publiques |
| --- | --- |
| [Scream](https://github.com/duncanthrax/scream) | Sortie PCM réseau par défaut, avec restrictions de signature sur Windows récent. Inadapté à une entrée strictement locale. |
| [Sunshine](https://github.com/LizardByte/Sunshine/blob/master/src/platform/windows/audio.cpp), [Apollo et Steam Streaming Microphone](https://github.com/JimothySnicket/moonlight-mic/blob/main/docs/using/setup.md) | Sunshine référence les haut-parleurs Steam. Apollo décrit un micro dépendant des pilotes Valve. Aucun droit explicite de redistribution libre de ces pilotes trouvé dans les sources examinées. |
| [SoniCanvas](https://github.com/open-string/sonicanvas-windows-driver), [Relink](https://github.com/Black-Sheep-Software/relink-mic-driver), [Echoline](https://github.com/1elevenop/Echoline), [ACX](https://github.com/jlpetz/acx-ll-cable-filter), [Apollo VMic](https://github.com/Synaph-Software/apollo-virtual-microphone) | Paquets d’essai ou non signés selon les auteurs. [OBS Virtual Mic](https://github.com/R1kkku/OBS-Virtual-Mic-Plugin/releases) n’a pas de version publiée. Les fichiers DeckX examinés séparément échouent au contrôle de catalogue. |
| [Baron Bridge](https://github.com/baron-potato-audio/baron-bridge), [winaudio](https://github.com/sinaryorg/winaudio) | Rendu WASAPI ou capture du son des applications. Aucun micro système indépendant établi. |
| [OSSign](https://github.com/OSSign/.github/blob/main/profile/README.md) | Initiative de signature libre ayant travaillé sur usbip-win2. Explorer le parrainage d’un pilote dédié, avec prise en charge explicite de la [qualification de production Microsoft](https://learn.microsoft.com/en-us/windows-hardware/drivers/dashboard/driver-signing-offerings). Acceptation et coût inconnus. Autre option propriétaire, négocier directement avec VB-Audio. Aucun contact engagé. |

Cette seconde enquête s’est limitée à la lecture de sources et de résultats publics. Aucun pilote installé, aucune modification des réglages Windows et aucun test physique réalisé.
