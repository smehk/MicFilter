using System;
using System.Buffers.Binary;
using System.ComponentModel;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

// ABI of usbip-win2 v.0.9.8.1, include/usbip/vhci.h. No persistent attachment.
sealed class WindowsController : IDisposable
{
    static Guid Interface=new("B4030C06-DC5F-4FCC-87EB-E5515A0935C0");
    [DllImport("cfgmgr32.dll",CharSet=CharSet.Unicode)]
    static extern uint CM_Get_Device_Interface_List_SizeW(out uint size,ref Guid cls,string id,uint flags);
    [DllImport("cfgmgr32.dll",CharSet=CharSet.Unicode)]
    static extern uint CM_Get_Device_Interface_ListW(ref Guid cls,string id,[Out] char[] chars,uint size,uint flags);
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern bool DeviceIoControl(SafeFileHandle device,uint code,byte[] request,int length,
        [Out] byte[] result,int capacity,out int used,IntPtr overlapped);

    readonly SafeFileHandle handle;
    int port;
    static void VerifyDriver(string name,string expected)
    {
        string path=Microsoft.Win32.Registry.GetValue(
            @"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\"+name,"ImagePath",null) as string;
        if(string.IsNullOrEmpty(path))throw new IOException("Pilote absent : "+name);
        if(path.StartsWith(@"\SystemRoot\",StringComparison.OrdinalIgnoreCase))
            path=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),path[12..]);
        else if(path.StartsWith(@"\??\"))path=path[4..];
        else if(!Path.IsPathRooted(path))path=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),path);
        if(!Path.GetFileName(path).Equals(name+".sys",StringComparison.OrdinalIgnoreCase) ||
           !Path.GetFullPath(path).StartsWith(Environment.SystemDirectory+@"\",StringComparison.OrdinalIgnoreCase))
            throw new IOException("Unexpected driver path");
        using var sys=File.OpenRead(path);
        if(Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(sys))!=expected)
            throw new IOException("Unexpected driver version");
    }
    public WindowsController()
    {
        VerifyDriver("usbip2_ude","ABD4FC43DCE40E027E4ACC884CBFE92433E026206F6565C5EE5284A39441169A");
        VerifyDriver("usbip2_filter","B93A5FC3C23D56F9B49634742374E32F269E53F764CAA2D5FCB43E3259F7ECED");
        if(CM_Get_Device_Interface_List_SizeW(out uint size,ref Interface,null,0)!=0 || size<=1 || size>65536)
            throw new IOException("Contrôleur usbip-win2 absent");
        char[] names=new char[size];
        if(CM_Get_Device_Interface_ListW(ref Interface,null,names,size,0)!=0)throw new IOException("Inventaire USB");
        var paths=new string(names).Split('\0',StringSplitOptions.RemoveEmptyEntries);
        if(paths.Length!=1)throw new IOException("Contrôleur ambigu");
        handle=File.OpenHandle(paths[0],FileMode.Open,FileAccess.ReadWrite,FileShare.ReadWrite);
    }
    static void Put(byte[] buffer,int offset,int value)=>BinaryPrimitives.WriteInt32LittleEndian(buffer.AsSpan(offset),value);
    internal static byte[] Request(DirectServer server)
    {
        // 4 byte base, 1100 byte aligned location, 16 byte serial, 1 bool and 3 padding.
        var request=new byte[1124];
        Put(request,0,request.Length);
        Encoding.ASCII.GetBytes(server.Bus,request.AsSpan(12,31));
        Encoding.ASCII.GetBytes(server.Port.ToString(System.Globalization.CultureInfo.InvariantCulture),request.AsSpan(44,31));
        Encoding.ASCII.GetBytes("127.0.0.1",request.AsSpan(76,1024));
        return request;
    }
    public void Attach(DirectServer server)
    {
        if(port!=0)throw new InvalidOperationException("Already attached");
        var input=Request(server);
        var output=new byte[8];
        if(!DeviceIoControl(handle,0x22e018,input,input.Length,output,8,out int used,IntPtr.Zero))
            throw new Win32Exception(Marshal.GetLastWin32Error(),"Attachement USB/IP, erreur "+Marshal.GetLastWin32Error());
        int value=BinaryPrimitives.ReadInt32LittleEndian(output.AsSpan(4));
        if(used!=8 || value<=0)throw new IOException("Réponse USB/IP invalide");
        port=value;
    }
    public void Detach()
    {
        if(port<=0)return;
        var input=new byte[8];
        Put(input,0,8);Put(input,4,port);
        if(!DeviceIoControl(handle,0x22e004,input,8,null,0,out _,IntPtr.Zero))
            throw new Win32Exception(Marshal.GetLastWin32Error());
        port=0;
    }
    public void Dispose(){try{Detach();}finally{handle.Dispose();}}
}
