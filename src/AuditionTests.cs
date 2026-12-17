using System;
using NAudio.Wave;
using NAudio.CoreAudioApi;

partial class Host
{
    static void TestAudition()
    {
        const string mixer = "VB-Audio Voicemeeter VAIO";
        if (!MixerPlayback(DataFlow.Render, mixer) || MixerPlayback(DataFlow.Capture, mixer) ||
            MixerPlayback(DataFlow.Render, "VB-Audio Virtual Cable") || MixerPlayback(DataFlow.Render, Brand.Name))
            throw new Exception("VoiceMeeter routing");
        level = 0;
        Setup();
        try
        {
            var pipe = new Pipe();
            var f = WaveFormat.CreateIeeeFloatWaveFormat(48000,1);
            byte[] input = new byte[480*4], discard = new byte[480*8];
            var random = new Random(29);
            using var clip = Audition.Begin();
            for (int frame = 0; frame < 503; frame++)
            {
                for (int i = 0; i < 480; i++) BitConverter.TryWriteBytes(input.AsSpan(i*4), (float)random.NextDouble() * .02f);
                pipe.Feed(input,input.Length,f);
                pipe.queue.Read(discard,0,discard.Length);
            }
            if (!clip.Ready || Audition.Recording || !clip.Before.AsSpan().SequenceEqual(clip.After)
                || clip.Before[5000] == 0) throw new Exception("Décalage de la comparaison");
            var read = new Audition.Replay(clip.After);
            int total = 0, n;
            while ((n = read.Read(discard,0,discard.Length)) != 0) total += n;
            if (total != Audition.Length * 8) throw new Exception("Durée de lecture");
            clip.Dispose();
            if (Array.Exists(clip.Before, v => v != 0) || Array.Exists(clip.After, v => v != 0))
                throw new Exception("Effacement incomplet");
            using var other = Audition.Begin();
            level = 80;
            pipe.Feed(input,input.Length,f);
            if (!other.Discarded || !Audition.Idle.WaitOne(0)) throw new Exception("Annulation");
            Console.WriteLine("Audition 5s aligned, playback length, cancellation and wipe OK");
        }
        finally { CloseFx(); }
    }
}
