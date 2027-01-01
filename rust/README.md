# Portage de MicFilter en Rust (en cours)

La version C# dans `src/` reste la version publiée. Rien ici n'est livré.

Fait et comparé à l'original :
- traitement du son (`dsp.rs`) : sortie identique à l'octet près (`tests/RustParity`, 6 réglages) ;
- micro virtuel USB (`usb.rs`) : 32 réponses sur 32 identiques (`tests/usb_parity.py`).

Écrit mais jamais exécuté : pilote (`driver.rs`), capture et périphériques (`engine.rs`).

Reste : fenêtre et 6 thèmes animés (environ 2 500 lignes C# : Panel, Themes, Pixel, OrbitDial,
Menus, *Motion, Vertical, ThemeDial, ListenWindow), icône de zone de notification, écoute d'essai,
réglages, 7 langues, mises à jour et installateur.
