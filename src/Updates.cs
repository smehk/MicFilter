using System;
using System.Diagnostics;
using System.IO;
using System.Net.Http;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.Win32;

// No access to the audio pipeline. One bounded background check per installed launch.
public static class Updates
{
    const string Settings = @"Software\MicFilter";
    const string Uninstall = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\RNNoise4_is1";
    const string Releases = "https://github.com/smehk/MicFilter/releases/";
    const string Manifest = "https://raw.githubusercontent.com/smehk/MicFilter/main/MicFilter.update";
    const string PublicKey = "MIIBojANBgkqhkiG9w0BAQEFAAOCAY8AMIIBigKCAYEAw0bST53hGlPJ96995s9Gk7uUf+mr47PicynQx6thl0iEczqzOh4j6a+lRrULFj8+pSCYFa9qjGqMRtV8zyAyqH1bWL6xggl9tu4hl+S5H3jYf3Qyff/t/3aQOuXzJY0MkSbYd2PYJdwS1YqFKOoaTiGefyLQX+HH7JG6HAXCSO7uNOZEFnRqwBPb4GuIGVdGxroCoIfeyGoaLq3xhZL1xPZHsm1KbdGxG2MRRnINK5BRZ27UGHXkJbwYHRNkqneAtPoX7tvodQ7A3QDMcaHmohVsV3YnkkeYxP4nukACVFOQvdzXnwfeYRjIDmm0lQzQxaY4+vVOCyTlMikPkcSNkvrua+wnhHlCAik0Fa8lyhqF4WdEusIKq7yVcfDlq2n6IdZHzWz5GtRu0QFcKwZ+haLYfitBXZWeathEjbV9Lxn1qx3bs4EQgg8J11bU77NAPBY51wIu1g+s6cYGx7wggmNFNC7wHnwlgJXPVDLt7skua/RgRFhbvsi1Z0CWtKvVAgMBAAE=";
    static readonly Version Current = Version.Parse(typeof(Updates).Assembly.GetName().Version.ToString(3));
    static readonly string Folder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "MicFilter", "Updates");
    static readonly CancellationTokenSource Stop = new();
    static volatile byte[] ready;
    static string Package => Path.Combine(Folder, "MicFilter-Setup.exe");

    internal static bool Enabled
    {
        get
        {
            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(Settings);
                return key?.GetValue("AutoUpdate", 1) is 1 || key == null;
            }
            catch { return false; }
        }
        set
        {
            try
            {
                using var key = Registry.CurrentUser.CreateSubKey(Settings);
                key.SetValue("AutoUpdate", value ? 1 : 0);
            }
            catch { return; }
            if (!value) Stop.Cancel();
        }
    }

    static bool Installed()
    {
        if (!Enabled || Stop.IsCancellationRequested) return false;
        using var key = Registry.CurrentUser.OpenSubKey(Uninstall);
        return key?.GetValue("InstallLocation") is string location &&
            Path.IsPathFullyQualified(location) &&
            Path.GetFullPath(Path.Combine(location, "MicFilter.exe")).Equals(Environment.ProcessPath, StringComparison.OrdinalIgnoreCase) &&
            key.GetValue("DisplayVersion") as string == Current.ToString();
    }

    static (Version Version, byte[] Hash) Verify(string manifest)
    {
        var parts = manifest.Split(' ');
        if (parts.Length != 4 || parts[0] != "MicFilter.win-x64" || parts[2].Length != 64)
            throw new InvalidDataException();
        using var key = RSA.Create();
        key.ImportSubjectPublicKeyInfo(Convert.FromBase64String(PublicKey), out _);
        var signed = Encoding.ASCII.GetBytes(string.Join(" ", parts, 0, 3));
        if (!key.VerifyData(signed, Convert.FromBase64String(parts[3]), HashAlgorithmName.SHA256, RSASignaturePadding.Pss))
            throw new InvalidDataException();
        var version = Version.Parse(parts[1]);
        if (version.ToString(3) != parts[1]) throw new InvalidDataException();
        return (version, Convert.FromHexString(parts[2]));
    }

    internal static void Start(Action onReady, Action<int> progress) => _ = Task.Run(async () =>
    {
        try
        {
            if (!Installed()) return;
            using var timeout = CancellationTokenSource.CreateLinkedTokenSource(Stop.Token);
            timeout.CancelAfter(TimeSpan.FromMinutes(5));
            var token = timeout.Token;
            using var client = new HttpClient(new HttpClientHandler { UseCookies = false, MaxAutomaticRedirections = 4 })
                { MaxResponseContentBufferSize = 2048 };
            client.DefaultRequestHeaders.UserAgent.ParseAdd("MicFilter");
            // HttpClient on .NET 10 disallows HTTPS to HTTP redirects.
            string manifest = await client.GetStringAsync(Manifest, token);
            var (version, hash) = Verify(manifest);
            if (version <= Current)
            {
                File.Delete(Package);
                return;
            }

            Directory.CreateDirectory(Folder);
            if (File.Exists(Package) && Matches(Package, hash)) { ready = hash; onReady(); return; }
            using var response = await client.GetAsync(Releases + $"download/v{version}/MicFilter-Setup.exe",
                HttpCompletionOption.ResponseHeadersRead, token);
            response.EnsureSuccessStatusCode();
            if (response.Content.Headers.ContentLength is not long size || size < 1048576 || size > 200 * 1048576) return;
            using var stream = await response.Content.ReadAsStreamAsync(token);
            int reported = 0;
            progress(0);
            string partial = Package + ".partial";
            try
            {
                using (var file = new FileStream(partial, FileMode.Create, FileAccess.Write, FileShare.None))
                {
                    var buffer = new byte[65536];
                    int count;
                    while ((count = await stream.ReadAsync(buffer, token)) > 0)
                    {
                        if (file.Length + count > size) return;
                        await file.WriteAsync(buffer.AsMemory(0, count), token);
                        int percent = (int)(file.Length * 100 / size);
                        if (percent != reported) progress(reported = percent);
                    }
                    if (file.Length != size) return;
                }
                if (!Matches(partial, hash) || !Installed()) return;
                File.Move(partial, Package, true);
                ready = hash; onReady();
            }
            finally { File.Delete(partial); }
        }
        catch { /* Retry on next launch. */ }
        finally { if (ready == null) progress(-1); }
    });

    public static bool TestRelease(string setup, string expectedVersion)
    {
        string manifest = File.ReadAllText(Path.Combine(Path.GetDirectoryName(setup), "MicFilter.update"));
        var (version, hash) = Verify(manifest);
        if (version.ToString() != expectedVersion || !Matches(setup, hash)) return false;
        try { Verify(manifest.Replace(" " + version + " ", " 999.999.999 ")); }
        catch (InvalidDataException) { return true; }
        return false;
    }

    static bool Matches(string path, byte[] expected)
    {
        using var stream = File.OpenRead(path);
        return stream.Length <= 200 * 1048576 && SHA256.HashData(stream).AsSpan().SequenceEqual(expected);
    }

    internal static void InstallReady(bool hidden, string locale)
    {
        try
        {
            var expected = ready;
            if (expected == null || !Installed()) return;
            // Deny writes and deletion from final verification until process creation.
            using var locked = File.OpenRead(Package);
            if (locked.Length > 200 * 1048576 || !SHA256.HashData(locked).AsSpan().SequenceEqual(expected)) return;
            using var setup = Process.Start(new ProcessStartInfo(Package,
                (hidden ? "/VERYSILENT" : "/SILENT") + " /LANG=" + locale + " /SUPPRESSMSGBOXES /NORESTART /NOCLOSEAPPLICATIONS /NORESTARTAPPLICATIONS /SP- /MFRESTART=" + (hidden ? "tray" : "open"))
                { UseShellExecute = false, WorkingDirectory = Folder });
        }
        catch { /* Leave the installed version in place. */ }
    }
}
