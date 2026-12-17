using System;
using System.Buffers.Binary;
using System.Text;
using NAudio.Wave;

// Full-speed UAC1, one synchronous mono IN endpoint, no USB playback stream.
sealed class Microphone
{
    internal const int Packet = 96; // 48 mono signed 16-bit samples per millisecond.
    internal static readonly byte[] Device = [18,1,16,1,0,0,0,64,255,255,2,202,1,0,1,2,3,1];
    internal static readonly byte[] Config = [
        9,2,100,0,2,1,0,128,50,
        9,4,0,0,0,1,1,0,2,
        9,36,1,0,1,30,0,1,1,
        12,36,2,1,1,2,0,1,0,0,0,2,
        9,36,3,2,1,1,0,1,0,
        9,4,1,0,0,1,2,0,2,
        9,4,1,1,1,1,2,0,2,
        7,36,1,2,1,1,0,
        11,36,2,1,1,2,16,1,128,187,0,
        9,5,129,13,Packet,0,1,0,0,
        7,37,1,0,0,0,0
    ];

    readonly byte[][] strings;
    readonly BufferedWaveProvider source;
    readonly byte[] scratch = new byte[Packet*4*32];
    byte configuration, alternate;
    public bool Active => alternate == 1;
    public Microphone(BufferedWaveProvider source,string name)
    {
        if(source.WaveFormat.SampleRate!=48000 || source.WaveFormat.Channels!=2 ||
           source.WaveFormat.Encoding!=WaveFormatEncoding.IeeeFloat || source.WaveFormat.BitsPerSample!=32)
            throw new ArgumentException("Expected 48 kHz stereo float");
        this.source=source;
        strings=[[4,3,9,4],StringDescriptor(name+" Lab"),StringDescriptor(name),StringDescriptor("MF-DIRECT-001")];
    }
    static byte[] StringDescriptor(string s)
    {
        var result=new byte[checked((byte)(2+2*s.Length))];
        result[0]=(byte)result.Length;
        result[1]=3;
        Encoding.Unicode.GetBytes(s,result.AsSpan(2));
        return result;
    }
    public void Reset()
    {
        configuration=alternate=0;
        source.ClearBuffer();
        Array.Clear(scratch);
    }
    public int Control(ReadOnlySpan<byte> request,Span<byte> dst)
    {
        int value=BinaryPrimitives.ReadUInt16LittleEndian(request[2..]);
        int index=BinaryPrimitives.ReadUInt16LittleEndian(request[4..]);
        int size=BinaryPrimitives.ReadUInt16LittleEndian(request[6..]);
        if(size>dst.Length)return -32;
        switch(request[0],request[1])
        {
            case (128,6):
                byte[] data=value switch {
                    0x100=>Device, 0x200=>Config,
                    >=0x300 and <=0x303=>strings[value-0x300], _=>null
                };
                if(data==null)return -32;
                int count=Math.Min(size,data.Length);
                data.AsSpan(0,count).CopyTo(dst);
                return count;
            case (0,5) when value<=127 && size==0 && index==0: return 0;
            case (0,9) when value<=1 && size==0 && index==0:
                Reset(); configuration=(byte)value; return 0;
            case (128,8) when size==1: dst[0]=configuration; return 1;
            case (1,11) when configuration==1 && index<=1 && value<=index && size==0:
                if(index==1){alternate=(byte)value;source.ClearBuffer();Array.Clear(scratch);}
                return 0;
            case (129,10) when configuration==1 && index<=1 && size==1:
                dst[0]=index==0?(byte)0:alternate;return 1;
            case (128 or 129 or 130,0) when size==2: dst[..2].Clear();return 2;
            case (162,129) when value==256 && index==129 && size==3:
                dst[0]=128;dst[1]=187;dst[2]=0;return 3;
            default:return -32;
        }
    }
    public void Capture(Span<byte> mono)
    {
        if(!Active || mono.Length%Packet!=0 || mono.Length*4>scratch.Length)
            throw new InvalidOperationException("Invalid audio transfer");
        // Both channels of the engine output contain the same sample.
        int read=source.Read(scratch,0,mono.Length*4);
        mono.Clear();
        for(int i=0;i+8<=read;i+=8){
            float value=BitConverter.ToSingle(scratch,i);
            int pcm=float.IsFinite(value)?(int)MathF.Round(Math.Clamp(value,-1,1)*32768):0;
            BinaryPrimitives.WriteInt16LittleEndian(mono[(i/4)..],(short)Math.Clamp(pcm,-32768,32767));
        }
    }
}
