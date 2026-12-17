using System;
using System.Collections.Concurrent;
using System.Runtime.InteropServices;
using NAudio.CoreAudioApi;

partial class Host
{
    // Look up two keys directly. NAudio 2.2.1 walks the entire property store
    // to test each key and repeats that walk to fetch its value.
    sealed record EndpointNames(string Label, string Interface)
    {
        static readonly ConcurrentDictionary<string, EndpointNames> Cache = new();
        public static void Clear(string id)
        {
            if (id == null) Cache.Clear();
            else Cache.TryRemove(id, out _);
        }

        public static EndpointNames Read(MMDevice d)
        {
            return Cache.GetOrAdd(d.ID, id =>
            {
                try
                {
                    var enumerator = (IEndpoints)Activator.CreateInstance(Type.GetTypeFromCLSID(
                        new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));
                    try
                    {
                        enumerator.GetDevice(id, out var endpoint);
                        try
                        {
                            endpoint.OpenPropertyStore(0, out var store);
                            try
                            {
                                return new EndpointNames(ReadString(store, PropertyKeys.PKEY_Device_FriendlyName),
                                    ReadString(store, PropertyKeys.PKEY_DeviceInterface_FriendlyName));
                            }
                            finally { Marshal.ReleaseComObject(store); }
                        }
                        finally { Marshal.ReleaseComObject(endpoint); }
                    }
                    finally { Marshal.ReleaseComObject(enumerator); }
                }
                catch (COMException) { return new EndpointNames(d.FriendlyName, d.DeviceFriendlyName); }
            });
        }

        [StructLayout(LayoutKind.Explicit, Size = 24)]
        struct Variant
        {
            [FieldOffset(0)] public ushort Type;
            [FieldOffset(8)] public IntPtr Text;
        }
        [DllImport("ole32.dll")] static extern int PropVariantClear(ref Variant v);
        static string ReadString(IStore store, PropertyKey key)
        {
            store.GetValue(ref key, out var value);
            try
            {
                if (value.Type != (ushort)VarEnum.VT_LPWSTR || value.Text == IntPtr.Zero)
                    throw new COMException("Propriété audio absente");
                return Marshal.PtrToStringUni(value.Text);
            }
            finally { PropVariantClear(ref value); }
        }

        // Windows SDK mmdeviceapi.h and propsys.h, method order is part of the ABI.
        [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IEndpoints
        {
            void EnumAudioEndpoints(int flow, int mask, out IntPtr collection);
            void GetDefaultAudioEndpoint(int flow, int role, out IEndpoint device);
            void GetDevice([MarshalAs(UnmanagedType.LPWStr)] string id, out IEndpoint device);
        }
        [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IEndpoint
        {
            void Activate(ref Guid iid, int context, IntPtr args, out IntPtr result);
            void OpenPropertyStore(int access, out IStore store);
        }
        [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IStore
        {
            void GetCount(out uint count);
            void GetAt(uint index, out PropertyKey key);
            void GetValue(ref PropertyKey key, out Variant value);
        }
    }
}
