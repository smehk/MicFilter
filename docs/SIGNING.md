# Signing

The binaries are not Authenticode signed yet.

Files to sign: `MicFilter.exe`, `MicFilter.dll` and the setup. Third-party DLLs keep their publisher's signature.

Order: build, sign the program, build the installer, sign the installer, then compute the SHA-256 sums and update the WinGet manifest. The update signature (RSA-PSS) is separate and does not replace it. The usbip-win2 driver keeps its own signature.

Check a file with `Get-AuthenticodeSignature <file>`.
