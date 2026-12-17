using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using Microsoft.Win32;

// Build as a 64-bit .NET Framework executable with the six exact manifest resources.
// --check only hashes embedded data. --install requires an explicit UAC elevation.
// Exit codes: 0 success, 1 invalid payload, 2 usage, 3 admin or architecture,
// 4 existing installation, 5 installation failure, 6 incomplete rollback,
// 3010 Windows reported that a reboot is necessary. Never initiate a reboot.
internal static class Controller
{
    private static readonly Dictionary<string,string> Expected = new Dictionary<string,string>
    {

         {"usbip2_filter.cat", "F259D60BDB5AD9D7A976418BFC9156B788DFCEC9B67C8D05D036EB03FB18FFE1"},
         {"usbip2_filter.inf", "B7FE01B04793D2F83CF3407601F2C835F1A10C2618E32A52C8FDEF1DA6B79BFF"},
         {"usbip2_filter.sys", "B93A5FC3C23D56F9B49634742374E32F269E53F764CAA2D5FCB43E3259F7ECED"},
         {"usbip2_ude.cat", "84DD6CC5985857ADF1514A9EE202210FF3EE1384C9BE40FD49D6810E23E25F3A"},
         {"usbip2_ude.inf", "1AE9E8DC497929DE1A6BE1291AE1DCA6A19E7FD6C0351E8C266F65DD91F15073"},
         {"usbip2_ude.sys", "ABD4FC43DCE40E027E4ACC884CBFE92433E026206F6565C5EE5284A39441169A"},
    };

    private const string Hardware = @"ROOT\USBIP_WIN2\UDE";
    private const string SystemKey = @"SYSTEM\CurrentControlSet\";
    private static Guid ControllerInterface = new Guid("B4030C06-DC5F-4FCC-87EB-E5515A0935C0");
    [StructLayout(LayoutKind.Sequential)] struct Device {public uint Size;public Guid ClassId;public uint DevInst;public IntPtr Reserved;}
    [DllImport("setupapi.dll",SetLastError=true)] static extern IntPtr SetupDiCreateDeviceInfoList(ref Guid g,IntPtr parent);
    [DllImport("setupapi.dll",SetLastError=true,CharSet=CharSet.Unicode)] static extern bool SetupDiCreateDeviceInfoW(IntPtr set,string name,ref Guid g,string desc,IntPtr p,uint flags,ref Device dev);
    [DllImport("setupapi.dll",SetLastError=true,CharSet=CharSet.Unicode)] static extern bool SetupDiSetDeviceRegistryPropertyW(IntPtr set,ref Device dev,uint prop,byte[] value,uint length);
    [DllImport("setupapi.dll",SetLastError=true)] static extern bool SetupDiCallClassInstaller(uint op,IntPtr set,ref Device dev);
    [DllImport("setupapi.dll",SetLastError=true,CharSet=CharSet.Unicode)] static extern bool SetupDiGetDeviceInstanceIdW(IntPtr set,ref Device dev,StringBuilder value,int length,out int needed);
    [DllImport("setupapi.dll")] static extern bool SetupDiDestroyDeviceInfoList(IntPtr set);
    static void Check(bool ok){if(!ok) throw new Win32Exception(Marshal.GetLastWin32Error());}
    [DllImport("setupapi.dll", SetLastError=true, CharSet=CharSet.Unicode)]
    static extern bool SetupCopyOEMInfW(string source, string media, uint type, uint flags,
        StringBuilder destination, uint capacity, IntPtr required, IntPtr part);
    [DllImport("setupapi.dll", SetLastError=true, CharSet=CharSet.Unicode)]
    static extern bool SetupUninstallOEMInfW(string file, uint flags, IntPtr reserved);
    [DllImport("setupapi.dll", SetLastError=true)]
    static extern bool SetupDiRemoveDevice(IntPtr set, ref Device device);
    [DllImport("cfgmgr32.dll", CharSet=CharSet.Unicode)]
    static extern uint CM_Get_Device_Interface_List_SizeW(out uint size,ref Guid cls,string id,uint flags);
    [DllImport("cfgmgr32.dll")]
    static extern uint CM_Get_DevNode_Status(out uint status,out uint problem,uint node,uint flags);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern bool CreateDirectoryW(string name, IntPtr attributes);

    static string Digest(byte[] data)
    {
        using (var sha = SHA256.Create())
            return BitConverter.ToString(sha.ComputeHash(data)).Replace("-", "");
    }

    static Dictionary<string,byte[]> ReadPayload()
    {
        var data = new Dictionary<string,byte[]>();
        foreach (var file in Expected)
        {
            using (var source = Assembly.GetExecutingAssembly().GetManifestResourceStream(file.Key))
            using (var stream = new MemoryStream())
            {
                if (source == null || source.Length > 1024*1024) throw new InvalidDataException();
                source.CopyTo(stream);
                var bytes = stream.ToArray();
                if (Digest(bytes) != file.Value) throw new InvalidDataException();
                data.Add(file.Key, bytes);
            }
        }
        return data;
    }

    static bool Existing()
    {
        using (var services = Registry.LocalMachine.OpenSubKey(SystemKey + "Services"))
            foreach (string service in services.GetSubKeyNames())
                if (service.StartsWith("usbip", StringComparison.OrdinalIgnoreCase)) return true;
        string repo = Path.Combine(Environment.SystemDirectory, @"DriverStore\FileRepository");
        if (Directory.GetDirectories(repo, "usbip*.inf_*").Length != 0) return true;
        using (var devices = Registry.LocalMachine.OpenSubKey(SystemKey + @"Enum\ROOT\USB"))
        {
            if (devices == null) return false;
            foreach (string name in devices.GetSubKeyNames())
            using (var instance = devices.OpenSubKey(name))
            {
                if (instance == null) return true;
                var ids = instance.GetValue("HardwareID") as string[];
                if (ids != null && Array.Exists(ids, id => Hardware.Equals(id,StringComparison.OrdinalIgnoreCase)))
                    return true;
            }
        }
        return false;
    }

    static bool Matches(string file,string expected)
    {
        return File.Exists(file) && Digest(File.ReadAllBytes(file)) == Expected[expected];
    }

    static bool ActiveDriver(string name)
    {
        string file = Registry.GetValue(@"HKEY_LOCAL_MACHINE\" + SystemKey + @"Services\" + name, "ImagePath", null) as string;
        if (String.IsNullOrEmpty(file)) return false;
        if (file.StartsWith(@"\SystemRoot\",StringComparison.OrdinalIgnoreCase))
            file = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),file.Substring(12));
        else if (file.StartsWith(@"\??\")) file = file.Substring(4);
        return Path.IsPathRooted(file) &&
            Path.GetFullPath(file).StartsWith(Environment.SystemDirectory + @"\",StringComparison.OrdinalIgnoreCase) &&
            String.Equals(Path.GetFileName(file), name + ".sys", StringComparison.OrdinalIgnoreCase) &&
            Matches(file,name + ".sys");
    }

    static bool Started(string instance, uint node)
    {
        uint size,status,problem;
        if (CM_Get_DevNode_Status(out status,out problem,node,0) != 0 || (status & 8) == 0 || problem != 0) return false;
        if (CM_Get_Device_Interface_List_SizeW(out size,ref ControllerInterface,instance,0) != 0 || size <= 1) return false;
        return ActiveDriver("usbip2_ude") && ActiveDriver("usbip2_filter");
    }

    // Only stage the extension INF. Never ask Windows to rebind physical USB hubs.
    static void Stage(string folder,string name,Stack<KeyValuePair<string,string>> added)
    {
        var path = new StringBuilder(260);
        // SPOST_PATH, SP_COPY_NOOVERWRITE. Existing packages are never added to rollback.
        Check(SetupCopyOEMInfW(Path.Combine(folder,name),null,1,8,path,260,IntPtr.Zero,IntPtr.Zero));
        string published = Path.GetFileName(path.ToString());
        if (!Regex.IsMatch(published,@"^oem[0-9]+\.inf$",RegexOptions.IgnoreCase))
            throw new InvalidDataException();
        added.Push(new KeyValuePair<string,string>(published,name));
    }

    static int Bind(string folder)
    {
        var start = new ProcessStartInfo(Path.Combine(Environment.SystemDirectory,"pnputil.exe"),
            "/add-driver \"" + Path.Combine(folder,"usbip2_ude.inf") + "\" /install");
        start.UseShellExecute = false;
        start.CreateNoWindow = true;
        start.WorkingDirectory = Environment.SystemDirectory;
        using (var process = Process.Start(start))
        {
            process.WaitForExit();
            return process.ExitCode;
        }
    }

    static int Provision(string folder)
    {
        var added = new Stack<KeyValuePair<string,string>>();
        var cls = new Guid("36FC9E60-C465-11CF-8056-444553540000");
        IntPtr set = SetupDiCreateDeviceInfoList(ref cls,IntPtr.Zero);
        Check(set != new IntPtr(-1));
        var device = new Device { Size = (uint)Marshal.SizeOf(typeof(Device)) };
        bool registered = false;
        try
        {
            Stage(folder,"usbip2_filter.inf",added);
            Stage(folder,"usbip2_ude.inf",added);
            Check(SetupDiCreateDeviceInfoW(set,"USB",ref cls,null,IntPtr.Zero,1,ref device));
            var ids = Encoding.Unicode.GetBytes(Hardware + "\0\0");
            Check(SetupDiSetDeviceRegistryPropertyW(set,ref device,1,ids,(uint)ids.Length));
            int needed;
            var id = new StringBuilder(260);
            Check(SetupDiGetDeviceInstanceIdW(set,ref device,id,260,out needed));
            Check(SetupDiCallClassInstaller(0x19,set,ref device));
            registered = true;
            int code = Bind(folder);
            if (code == 3010) return 3010;
            if (code != 0) throw new Win32Exception(code);
            for (int i=0; i<40; ++i)
            {
                Thread.Sleep(500);
                if (Started(id.ToString(),device.DevInst)) return 0;
            }
            throw new TimeoutException();
        }
        catch
        {
            // The device information set contains only this invocation's generated node.
            bool clean = !registered || SetupDiRemoveDevice(set,ref device);
            foreach (var item in added)
            {
                try
                {
                    string file = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"INF",item.Key);
                    if (!Matches(file,item.Value) || !SetupUninstallOEMInfW(item.Key,0,IntPtr.Zero)) clean = false;
                }
                catch { clean = false; }
            }
            return clean ? 5 : 6;
        }
        finally { SetupDiDestroyDeviceInfoList(set); }
    }

    static int Main(string[] args)
    {
        if (args.Length != 1 || (args[0] != "--check" && args[0] != "--install")) return 2;
        Dictionary<string,byte[]> data;
        try { data = ReadPayload(); } catch { return 1; }
        if (args[0] == "--check") return 0;
        try
        {
            if (!Environment.Is64BitProcess ||
                !new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator)) return 3;
            if (Existing()) return 4;
            string root = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
            if (!Path.IsPathRooted(root) || (File.GetAttributes(root) & FileAttributes.ReparsePoint) != 0) return 3;
            string folder = Path.Combine(root,"MicFilter-Stage-" + Guid.NewGuid().ToString("N"));
            Check(CreateDirectoryW(folder,IntPtr.Zero));
            try
            {
                foreach (var file in data)
                {
                    string path = Path.Combine(folder,file.Key);
                    using (var output = new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                        output.Write(file.Value,0,file.Value.Length);
                    if (!Matches(path,file.Key)) return 1;
                }
                return Provision(folder);
            }
            finally
            {
                foreach (string name in data.Keys)
                    try { File.Delete(Path.Combine(folder,name)); } catch (IOException) { }
                try { Directory.Delete(folder,false); } catch (IOException) { }
            }
        }
        catch { return 5; }
    }
}
