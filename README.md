<p align="center"><img src="docs/readme/micfilter-en.svg" width="960" alt="MicFilter · Microphone noise reduction for Windows"></p>

<p align="center"><b>English</b> · <a href="README.fr.md" lang="fr">Français</a></p>

<p align="center"><strong>Keep keyboard clicks and fan noise out of calls, games and streams.</strong><br>
MicFilter runs locally on your CPU. No account or dedicated GPU required.</p>

<p align="center"><a href="https://github.com/smehk/MicFilter/releases/download/v1.8.0/MicFilter-Setup.exe"><img src="docs/readme/setup-en.svg" width="306" alt="Download for Windows x64"></a><br>
<sub><a href="https://github.com/smehk/MicFilter/releases/tag/v1.8.0">v1.8.0 prerelease</a> · Windows x64 · 6 themes · 7 languages · USB driver included</sub></p>

<p align="center"><img src="docs/readme/signal-en.svg" width="960" alt="Your microphone → MicFilter → Discord, OBS or a game"></p>

<p align="center">In Discord, OBS or your game, select <strong>MicFilter (MicFilter)</strong> as your microphone.</p>

## Six themes, one installer

Choose a theme during setup or switch anytime in **Settings → Appearance**. All six use the same audio engine and keep your microphone and noise reduction settings.

<table align="center">
<tr>
<td width="50%" align="center" valign="middle">
<strong>Orbit</strong><br>
<img src="docs/readme/orbit-en.png" width="410" alt="Compact dial on a graphite background"><br>
<sub>Click a tick mark or turn the dial.</sub>
</td>
<td width="50%" align="center" valign="middle">
<strong>Vesper Rosé</strong><br>
<img src="docs/readme/vesper-rose-en.png" width="410" alt="Circular red liquid gauge on a black background"><br>
<sub>Drag up to increase noise reduction.</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="middle">
<strong>Vesper Lame</strong><br>
<img src="docs/readme/vesper-lame-en.png" width="410" alt="Blade marked from 100% to 0%"><br>
<sub>Drag left along the blade to increase noise reduction.</sub>
</td>
<td width="50%" align="center" valign="middle">
<strong>Vesper Déchue</strong><br>
<img src="docs/readme/vesper-dechue-en.png" width="410" alt="Vesper Déchue"><br>
<sub>Drag up to increase noise reduction.</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="middle">
<strong>Séraphine Satin</strong><br>
<img src="docs/readme/seraphine-en.png" width="410" alt="Pink ring framed by white wings"><br>
<sub>Drag the small bow around the ring.</sub>
</td>
<td width="50%" align="center" valign="middle">
<strong>Séraphine Lame</strong><br>
<img src="docs/readme/seraphine-lame-en.png" width="410" alt="Séraphine Lame"><br>
<sub>Drag up to increase noise reduction.</sub>
</td>
</tr>
</table>

Prefer the mouse wheel? Scroll over the dial or blade to adjust noise reduction in 20% steps.

## Install MicFilter

**Windows 10 (1903 or later) and Windows 11, x64 only.** The offline installer includes MicFilter, the audio engine and the usbip-win2 0.9.8.1 driver.

> [!IMPORTANT]
> Upgrades have been tested with the driver already installed. A first install on a clean PC is still unverified. The installer and its elevation helper are unsigned. The Microsoft-signed driver may affect USB 3 hubs and stays installed after you uninstall MicFilter. [Driver details (FR)](docs/Controle-USB.md)

Run **MicFilter-Setup.exe** and choose your language and theme. Windows will ask for administrator approval if the driver is missing. You may need to restart.

### Set up your microphone

<table align="center">
<tr>
<td width="44%" align="center"><img src="docs/readme/settings-en.png" width="410" alt="Settings with Appearance and Test my voice"></td>
<td width="56%">

**1. Choose your microphone** in MicFilter. Start at 80% and adjust the filter as you speak.

**2. Listen to your voice** under **Settings → Test my voice**. Speak for five seconds while typing. Compare **Before** and **After** with headphones.

**3. Open your voice app** and check that **MicFilter (MicFilter)** is selected as the input. Windows may switch your default microphone automatically.

</td>
</tr>
</table>

## Good to know

**Updates.** On 1.6.x or earlier, quit MicFilter from the tray and run this installer once. Starting with 1.7.0, installed copies check GitHub at launch, verify the signed manifest and installer hash, install the update and reopen. The microphone briefly disconnects during restart. From 1.8.0, download and verification progress appear inside MicFilter. The app briefly closes while the installer replaces its files silently. Windows startup stays silent. Turn off **Automatic updates** in Settings to skip network checks. Your audio stays on your PC.

<details>
<summary><strong>What does the dial show?</strong></summary>

The percentage sets noise reduction in 20% steps. The inner arc on Orbit and the small audio bars on the other themes show the sound reaching the virtual microphone. A fully filtered click won’t register. Discord may apply its own voice activity threshold.

**Raw audio** turns off filtering. Your microphone stays live. Click again to restore your previous setting.

</details>

<details>
<summary><strong>Where does my voice test go?</strong></summary>

Your microphone stays live during the test. People in a call can still hear you. Playback uses the default Windows multimedia output.

MicFilter processes audio locally with no telemetry. Both clips stay in memory and are cleared when you leave Settings, start a new test or reach one minute after recording. [Voice test guide (FR)](docs/Essai.md)

</details>

<details>
<summary><strong>How do I keep MicFilter running in the background?</strong></summary>

**−** minimizes to the taskbar. **×** hides the window in the system tray. **Quit** disconnects the virtual microphone. **Start with Windows** is on by default. You can turn it off in Settings.

Automatic selection follows the Windows communications microphone or finds another available input. If you picked a specific microphone, MicFilter waits for it to reconnect.

</details>

<details>
<summary><strong>How do I update or repair MicFilter?</strong></summary>

Quit MicFilter from the system tray and run the installer again. **Repair** reinstalls the same version. **Update** appears when the versions differ. Your preferences are preserved.

</details>

## Contributing

MicFilter captures audio through WASAPI and runs RNNoise through Werman’s plugin. The virtual microphone outputs 48 kHz mono, 16-bit PCM. At 0%, audio bypasses the VST and retains a 1,440-sample delay to stay aligned with the filtered signal. Those 30 ms exclude transport and voice app latency.

### Build and test on Windows x64

Use PowerShell 7 and a current Rust toolchain. The app lives in `rust/`; `src/` keeps the earlier C# version for reference.

```powershell
pwsh -File Build.ps1
pwsh -File tests/Windows.ps1 -Exe builds/publish/MicFilter.exe
cargo test --manifest-path rust/Cargo.toml
```

Keep the files in `builds/publish` together. Packaging also requires Python 3, the x64 .NET Framework compiler and Inno Setup 7 with `ISCC.exe` on your PATH. The first package build downloads and verifies the driver.

```powershell
pwsh -File Build.ps1 -Package -Compiler (Get-Command ISCC.exe).Source
```

**Testing priorities** include clean installs on Windows 10 and 11, USB reconnection after sleep and end-to-end latency during long calls. [Report an issue](https://github.com/smehk/MicFilter/issues) with your Windows version, microphone model and steps to reproduce.

Documentation in French · [Audio pipeline](docs/Audio.md) · [Test reports](docs/Validation.md) · [Changelog](CHANGELOG.md) · [Third-party licenses](docs/Licences.md)

[MicFilter](https://github.com/smehk/MicFilter) · [@smehk](https://github.com/smehk) · [GPL v3](LICENSE)
