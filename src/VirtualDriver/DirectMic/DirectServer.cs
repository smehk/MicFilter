using System;
using System.Buffers.Binary;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Security.Cryptography;
using System.Text;
using System.Threading;

sealed class DirectServer : IDisposable
{
    readonly Microphone mic;
    readonly TcpListener listener;
    readonly CancellationTokenSource stop=new();
    readonly byte[] bus=new byte[32];
    readonly byte[] request=new byte[48], packetInfo=new byte[32*16], reply=new byte[48+32*(96+16)];
    readonly record struct Transfer(int Id,int Frame,int Count,long Due);
    readonly List<Transfer> pending=new(16);
    public bool RequireSystem {get;init;}
    public int Owner {get;private set;}
    public int Port=>((IPEndPoint)listener.LocalEndpoint).Port;
    public string Bus { get; }="1-"+Convert.ToHexString(RandomNumberGenerator.GetBytes(12));
    public DirectServer(Microphone mic,int port=0)
    {
        this.mic=mic;
        listener=new TcpListener(IPAddress.Loopback,port);
        Encoding.ASCII.GetBytes(Bus,bus);
        listener.Server.ExclusiveAddressUse=true;
        listener.Start(1);
    }
    public void Dispose(){stop.Cancel();listener.Stop();}
    static int Get(byte[] b,int i)=>BinaryPrimitives.ReadInt32BigEndian(b.AsSpan(i));
    static void Put(byte[] b,int i,int v)=>BinaryPrimitives.WriteInt32BigEndian(b.AsSpan(i),v);
    static void Require(bool valid){if(!valid)throw new InvalidDataException("Unexpected USB/IP request");}
    void Import(NetworkStream stream)
    {
        stream.ReadExactly(request,0,40);
        Require(Get(request,0)==0x01118003 && Get(request,4)==0 &&
            CryptographicOperations.FixedTimeEquals(request.AsSpan(8,32),bus));
        byte[] header=new byte[320];
        Put(header,0,0x01110003);
        Encoding.ASCII.GetBytes("/sys/devices/micfilter/"+Bus,header.AsSpan(8));
        bus.CopyTo(header,264);
        Put(header,296,1);Put(header,300,1);Put(header,304,2);
        for(int i=0;i<6;i++)header[308+i]=Microphone.Device[8+(i^1)];
        header[317]=1;header[318]=1;header[319]=2;
        stream.Write(header);
    }
    void Header(int id,int status,int length)
    {
        reply.AsSpan(0,48).Clear();
        Put(reply,0,3);Put(reply,4,id);Put(reply,20,status);Put(reply,24,length);Put(reply,32,-1);
    }
    void Respond(NetworkStream stream,Transfer job)
    {
        int length=job.Count*Microphone.Packet;
        Header(job.Id,0,length);
        Put(reply,28,job.Frame);Put(reply,32,job.Count);
        mic.Capture(reply.AsSpan(48,length));
        for(int i=0;i<job.Count;i++){
            int p=48+length+16*i;
            Put(reply,p,i*96);Put(reply,p+4,96);Put(reply,p+8,96);Put(reply,p+12,0);
        }
        stream.Write(reply,0,48+length+16*job.Count);
    }
    void Receive(NetworkStream stream)
    {
        stream.ReadExactly(request);
        int id=Get(request,4),length=Get(request,24),count=Get(request,32);
        Require(Get(request,8)==0x10001);
        if(Get(request,0)==2){
            int target=Get(request,20);
            int index=-1;
            for(int i=0;i<pending.Count;i++)if(pending[i].Id==target){index=i;break;}
            if(index>=0)pending.RemoveAt(index);
            Array.Clear(reply,0,48);Put(reply,0,4);Put(reply,4,id);Put(reply,20,index<0?0:-104);
            stream.Write(reply,0,48);return;
        }
        Require(Get(request,0)==1);
        if(Get(request,16)==0){
            Require((count==0||count==-1) && length>=0 && length<=4096 &&
                length==BinaryPrimitives.ReadUInt16LittleEndian(request.AsSpan(46)) &&
                Get(request,12)==(request[40]>>7));
            if(Get(request,12)==0 && length!=0){stream.ReadExactly(reply,0,length);Header(id,-32,0);}
            else {
                int n=mic.Control(request.AsSpan(40),reply.AsSpan(48,Math.Min(length,256)));
                Header(id,Math.Min(0,n),Math.Max(0,n));
                if(!mic.Active){
                    foreach(var job in pending){Header(job.Id,-104,0);stream.Write(reply,0,48);}
                    pending.Clear();
                    Header(id,Math.Min(0,n),Math.Max(0,n));
                }
            }
            stream.Write(reply,0,48+Get(reply,24));return;
        }
        Require(Get(request,16)==1 && Get(request,12)==1 && count is >=1 and <=32 &&
            length==96*count && pending.Count<16);
        stream.ReadExactly(packetInfo,0,16*count);
        for(int i=0;i<count;i++)Require(Get(packetInfo,i*16)==96*i && Get(packetInfo,i*16+4)==96);
        if(!mic.Active){Header(id,-32,0);stream.Write(reply,0,48);return;}
        long now=Stopwatch.GetTimestamp();
        long due=Math.Max(now,pending.Count==0?now:pending[^1].Due)+count*Stopwatch.Frequency/1000;
        pending.Add(new Transfer(id,Get(request,28),count,due));
    }
    public void Run()
    {
        using var client=listener.AcceptTcpClient();
        listener.Stop();
        using var cancel=stop.Token.Register(client.Dispose);
        Owner=LocalPeer.Owner(client);
        if(RequireSystem && Owner!=4)throw new IOException("Unexpected USB/IP peer: "+Owner);
        client.NoDelay=true;client.ReceiveTimeout=4000;client.SendTimeout=4000;
        using var stream=client.GetStream();
        try {
            Import(stream);
            while(!stop.IsCancellationRequested){
                if(pending.Count>0){
                    long ticks=pending[0].Due-Stopwatch.GetTimestamp();
                    if(ticks<=0){Respond(stream,pending[0]);pending.RemoveAt(0);continue;}
                    if(!client.Client.Poll((int)Math.Max(1,ticks*1000000/Stopwatch.Frequency),SelectMode.SelectRead))continue;
                } else if(!client.Client.Poll(-1,SelectMode.SelectRead))continue;
                Receive(stream);
            }
        } catch(EndOfStreamException){}
        finally {mic.Reset();pending.Clear();Array.Clear(reply);}
    }
}
