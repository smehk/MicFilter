using System;
using System.Reflection;
partial class Host
{
    static Action RefreshUi;
    static class Brand
    {
        public static readonly string Name = typeof(Host).Assembly.GetCustomAttribute<AssemblyProductAttribute>().Product;
        // Stable across upgrades and marketing name changes.
        public const string Id = "Hushfin";
        public const string MutexName = @"Local\FifineRNNoise4UI";
        public const string ShowEvent = @"Local\FifineRNNoise4Show";
    }
}
