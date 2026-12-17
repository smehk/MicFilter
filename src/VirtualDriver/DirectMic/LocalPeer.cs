using System;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Runtime.InteropServices;

// Verify the connected loopback peer before disclosing any USB data.
static class LocalPeer
{
    [DllImport("iphlpapi.dll")]
    static extern uint GetExtendedTcpTable(IntPtr table, ref int size, bool sort, int family, int kind, uint reserved);
    public static int Owner(TcpClient client)
    {
        var peer=(IPEndPoint)client.Client.RemoteEndPoint;
        var local=(IPEndPoint)client.Client.LocalEndPoint;
        if(!peer.Address.Equals(IPAddress.Loopback)||!local.Address.Equals(IPAddress.Loopback))
            throw new IOException("Non-local USB transport");
        int size=0;
        for(int attempt=0;attempt<4;attempt++){
            IntPtr table=size==0?IntPtr.Zero:Marshal.AllocHGlobal(size);
            try{
                uint error=GetExtendedTcpTable(table,ref size,false,2,5,0);
                if(error==122 && size>0 && size<16*1024*1024) continue;
                if(error!=0 || table==IntPtr.Zero || size<4) break;
                int rows=Marshal.ReadInt32(table);
                if(rows<0 || rows>(size-4)/24)break;
                for(int i=0;i<rows;i++){
                    IntPtr row=table+4+i*24;
                    int Port(int offset)=>Marshal.ReadByte(row,offset)*256+Marshal.ReadByte(row,offset+1);
                    if(Marshal.ReadInt32(row)==5 && Port(8)==peer.Port && Port(16)==local.Port &&
                       Marshal.ReadInt32(row,4)==0x0100007f && Marshal.ReadInt32(row,12)==0x0100007f)
                        return Marshal.ReadInt32(row,20);
                }
            }finally{Marshal.FreeHGlobal(table);}
        }
        throw new IOException("USB client unavailable");
    }
}
