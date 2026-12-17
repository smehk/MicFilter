# Licences et origine des composants

Contrôle du 16 décembre 2026 pour l’édition Windows x64. L’application a été modifiée à cette date pour le traitement mono, le suivi des périphériques, l’interface et l’installation. Le code applicatif conserve la GNU GPL version 3 de la distribution reprise. Il est fourni sans garantie, dans les limites de la loi applicable. Les composants tiers conservent leurs licences.

| Élément | Régime et pièces à conserver |
| --- | --- |
| Application et scripts | GNU GPL v3, texte intégral dans LICENSE et PluginLicense.txt. Conserver le code source correspondant à chaque binaire, les fichiers de projet, l’icône et les scripts de construction et d’installation. Voir notamment les articles 5 et 6 de la [GPL v3](https://github.com/werman/noise-suppression-for-voice/blob/v1.22/LICENSE). |
| [Noise Suppression for Voice v1.22](https://github.com/werman/noise-suppression-for-voice/releases/tag/v1.22) | Plugin Werman non modifié, GNU GPL v3. PluginSource.zip contient le dépôt au tag v1.22 avec ses dépendances et les instructions de compilation dans .github/workflows/release.yml. |
| [RNNoise](https://github.com/xiph/rnnoise) intégré au plugin | BSD à trois clauses. Avis complet ci-dessous, reproduit depuis external/rnnoise/COPYING. Le nom de la fondation Xiph.Org et ceux des contributeurs ne valent pas approbation de cette application. |
| JUCE 7 et FST dans le plugin | Option GPL v3 de JUCE, certains modules sous ISC. En-têtes libres FST sous GPL v3 utilisés pour VST2 selon src/juce_plugin/CMakeLists.txt. Conserver external/JUCE/LICENSE.md, external/FST/LICENSE et les notices tierces de l’archive. |
| [NAudio.Core et NAudio.Wasapi 2.2.1](https://github.com/naudio/NAudio/tree/v2.2.1) | MIT, Mark Heath. Conserver NAudio.txt. Les empreintes NuGet sont dans packages.lock.json. |
| [.NET Runtime](https://github.com/dotnet/runtime) et [Windows Desktop](https://github.com/dotnet/winforms) 10.0.16 | MIT, .NET Foundation and Contributors. Conserver DotNet.txt, Desktop.txt et THIRD-PARTY-NOTICES.TXT de la version embarquée. Actualiser ces pièces lors d’une mise à jour. |
| [usbip-win2 0.9.8.1 x64](https://github.com/vadimgrn/usbip-win2/releases/tag/v.0.9.8.1) | BSD à deux clauses, Vadym Hrynchyshyn. Licence et avis intégraux dans dependencies/USBip.txt et Sources/USBip.txt. Seuls les six fichiers INF, SYS et CAT intacts du filtre et du contrôleur sont redistribués dans l’installeur. |
| [Inno Setup](https://jrsoftware.org/isinfo.php) | Outil de distribution de Jordan Russell et Martijn Laan. Conserver ses mentions et adresses dans le programme d’installation. |

Le curseur utilise du dessin WinForms natif. Le fichier React Bits et les anciennes implémentations restent en archive privée. Ne pas inclure le dossier archive dans une publication.

## Traçabilité du moteur

Les empreintes SHA-256 ci-dessous ont été calculées localement. Le ZIP Windows correspond au digest de [l’API de publication GitHub](https://api.github.com/repos/werman/noise-suppression-for-voice/releases/tags/v1.22). La DLL correspond octet pour octet au membre indiqué. Le ZIP source correspond au [téléchargement officiel du tag](https://codeload.github.com/werman/noise-suppression-for-voice/zip/refs/tags/v1.22) vérifié séparément. La DLL n’a pas été recompilée pour prouver une reproductibilité binaire.

| Fichier | SHA-256 |
| --- | --- |
| win-rnnoise.zip | 7fc1a031438c27cb5731bdd4b627cc890387752c26436fd7e7b29a9c67cc708e |
| win-rnnoise/vst/rnnoise_mono.dll | 02a4717d1d1b5140a7b1ed4d64d2fbed4af8838249f6777db5df183511928cb6 |
| PluginSource.zip | 149e26979488d110479de3add5e901eb28841a60670e7bd42d94deb330e934eb |

## Pilotes exclus

[VB-CABLE](https://vb-audio.com/Cable/) est un logiciel tiers propriétaire distribué en donationware. Le contrat de Vincent Burel livré dans Pilote/readme.txt distingue la copie du paquet intact et son intégration dans un autre installeur, qui exige l’accord de l’auteur. Aucun accord spécifique n’a été fourni. Ne livrer ni son programme d’installation ni ses pilotes dans le paquet applicatif. Consulter les [conditions de VB-Audio](https://vb-audio.com/Services/licensing.htm). Les recherches de pilote autonome sont séparées du paquet utilisateur.

## Avis RNNoise

```text
Copyright (c) 2007-2017, 2024 Jean-Marc Valin
Copyright (c) 2023 Amazon
Copyright (c) 2017, Mozilla
Copyright (c) 2005-2017, Xiph.Org Foundation
Copyright (c) 2003-2004, Mark Borgerding

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

- Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.

- Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.

- Neither the name of the Xiph.Org Foundation nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE FOUNDATION
OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```
