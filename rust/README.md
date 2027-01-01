# MicFilter en Rust

L’application complète : micro virtuel USB, filtre RNNoise, fenêtre, six thèmes, menus,
icône près de l’horloge, essai vocal, sept langues et mises à jour signées.

```powershell
cargo build --release --manifest-path rust/Cargo.toml
cargo test --release --manifest-path rust/Cargo.toml
pwsh -File Build.ps1 -Package
```

La version C# de `src/` reste comme référence ; `tests/RustParity` et `tests/usb_parity.py`
comparent le son et le protocole USB des deux versions.
