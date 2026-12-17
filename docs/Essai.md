# Comparer sa voix dans MicFilter

## Écoute de cinq secondes

1. La lecture suit la sortie multimédia Windows par défaut, y compris **VoiceMeeter Input**. Dans VoiceMeeter, envoyer cette tranche au casque et vérifier les bus de diffusion pour éviter de partager sa voix avec un appel. MicFilter et VB-CABLE restent exclus des sorties de test.
2. Dans le panneau principal, choisir le micro et le niveau de réduction à évaluer. Ouvrir les paramètres, puis **Tester ma voix**.
3. Cliquer sur **Parler 5 s**. Dire une phrase à volume normal, marquer une courte pause, puis finir à voix basse. Éviter de changer de micro ou de niveau pendant la prise.
4. Écouter **Avant**, puis **Après**. Les deux boutons rejouent le même passage, avec le même gain. Comparer le début des mots, les consonnes et le silence pendant la pause. À 0 %, les deux écoutes doivent restituer la voix brute.
5. Pour essayer un autre niveau, revenir au panneau principal, le régler puis refaire une prise. Les extraits du premier essai sont effacés en quittant les paramètres.

**Si un appel est en cours, le micro continue de transmettre pendant l’essai.** Le casque limite le risque de capter le son rejoué. L’édition Direct utilise le contrôleur USB déjà installé. L’essai ne change pas la sélection de la source physique.

## Conservation et alignement

La prise commence au clic. Les deux pistes utilisent chacune 240 000 échantillons mono en mémoire, soit cinq secondes à 48 kHz. La piste traitée ignore les 1 440 premiers échantillons pour compenser le retard du filtre. La lecture applique aux deux pistes un bref fondu de 5 ms aux extrémités.

MicFilter ne crée aucun fichier audio et n’envoie rien sur le réseau. Les deux tableaux sont remis à zéro en cas d’annulation, avant une nouvelle prise, lorsque le panneau d’essai est masqué ou une minute après que la prise est prête. Un changement de niveau ou de source pendant la capture interrompt la prise.

## Si la lecture échoue

Vérifier le microphone sélectionné et son accès dans Windows, puis la sortie multimédia par défaut. Avec VoiceMeeter, vérifier que le moteur tourne et que la tranche VAIO est audible sur la sortie casque. Une prise incomplète expire après neuf secondes.

Cet essai compare le traitement local. Il ne mesure ni la latence d’un appel ni le résultat après compression par Discord ou un autre logiciel. Voir aussi la [chaîne audio](Audio.md).
