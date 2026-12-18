using System;
using System.Windows.Forms;
using System.Drawing;

using System.IO;
using System.Threading;

using Microsoft.Win32;
partial class Host
{
    static bool previewing;
    static void ConfigureMenu(Popup menu, Action Open, Action Exit, Func<bool?, bool> startup, Action listen)
    {
        menu.Opening += (_, e) =>
        {
            if (menu.Items.Count == 0)
            {
                menu.AddRow(L(17), 1, (_, _) => Open());
                menu.AddRow(L(2), 4, (_, _) => listen());
                var auto = new Row(L(4), 2) { Checked = startup(null) };
                auto.Click += (_, _) => auto.Checked = startup(!auto.Checked);
                menu.Items.Add(auto);
                menu.Items.Add(new ToolStripSeparator());
                menu.AddRow(L(18), 3, (_, _) => Exit());
                menu.SizeRows();
            }
            menu.Items[0].Text = L(17);
            menu.Items[1].Text = L(2);
            menu.Items[2].Text = L(4);
            ((Row)menu.Items[2]).Checked = startup(null);
            menu.Items[4].Text = L(18);
            e.Cancel = false;
        };
    }

    // Local WinForms pump only. Includes child controls, dropdowns and the tray menu.
    sealed class MouseOnly : IMessageFilter, IDisposable
    {
        public MouseOnly() => Application.AddMessageFilter(this);
        public void Dispose() => Application.RemoveMessageFilter(this);
        public bool PreFilterMessage(ref Message message) =>
            message.Msg is >= 0x0100 and <= 0x0109; // WM_KEYFIRST through WM_KEYLAST
    }

    [STAThread]
    static void Main(string[] args)
    {
        ApplicationConfiguration.Initialize();
        using var mouseOnly = new MouseOnly();
        previewing = args.Length > 0 && args[0] is "--preview" or "test" or "--bench-ui" or "--preview-motion";
        if (!previewing) LoadLanguage();
        if (args.Length > 0 && args[0] == "--preview-motion")
        {
            using var demo = new Panel4();
            demo.RenderMotion();
            return;
        }
        if (args.Length > 0 && args[0] == "--bench-ui")
        {
            using var form = new Panel4();
            form.BenchUi(Array.IndexOf(args,"--regenerate")>=0);
            return;
        }
        if (args.Length > 0 && args[0] == "--preview")
        {
            mic = "Microphone (USB)"; status = "Actif";
            using var skin = new Panel4();
            skin.RenderSkin();
            return;
        }
        if (args.Length > 0 && args[0] == "test")
        {
            settings = Path.Combine(Path.GetTempPath(), Guid.NewGuid().ToString(), "test.txt");
            using var log = new StreamWriter("test.log") { AutoFlush = true }; Console.SetOut(log);
            foreach (int v in new[] { 0, 20, 40, 60, 80, 100 }) { level = v; Setup(); Console.WriteLine(v); Test(); CloseFx(); }
            TestAudition();
            level = 80; mic = "Microphone (USB)"; status = "Actif"; using var sample = Logo(); using var form = new Panel4 { Icon = sample }; form.Opacity = 0; form.RestorePanel(); Application.DoEvents(); using var bmp = new Bitmap(form.Width, form.Height); form.DrawToBitmap(bmp, new Rectangle(0, 0, form.Width, form.Height)); bmp.Save("panel.png"); form.Preview(); form.Audit(); return;
        }

        using var exitRequest = new EventWaitHandle(false, EventResetMode.AutoReset, Brand.Id + ".Quit");
        if (args.Length == 1 && args[0] == "--quit") { exitRequest.Set(); return; }
        using var single = new Mutex(true, Brand.MutexName, out bool owner);
        using var show = new EventWaitHandle(false, EventResetMode.AutoReset, Brand.ShowEvent);
        bool silent = Array.IndexOf(args, "--tray") >= 0;
        if (!owner) { if (!silent) show.Set(); return; }
        bool first = !File.Exists(settings);
        try { if (!first && int.TryParse(File.ReadAllText(settings), out int v0)) level = Math.Clamp((v0 + 10) / 20 * 20, 0, 100); } catch { }
        try { if (File.Exists(config)) source = File.ReadAllText(config); } catch { }
        using var logo = Logo();
        using var context = new WindowsFormsSynchronizationContext();
        using var tray = new NotifyIcon { Icon = logo, Text = Brand.Name, Visible = true };
        using var menu = new Popup();
        Panel4 win = null;
        bool diagnostic = Array.IndexOf(args, "--diagnostics") >= 0;
        using var visible = diagnostic ? new EventWaitHandle(false, EventResetMode.ManualReset, Brand.Id + ".Visible") : null;
        using var active = diagnostic ? new EventWaitHandle(false, EventResetMode.ManualReset, Brand.Id + ".Active") : null;

        void Open()
        {
            if (win == null)
            {
                win = new Panel4 { Icon = logo };
                win.Shown += (_, _) => win.Warm();
                win.VisibleChanged += (_, _) =>
                {
                    if (win.Visible) visible?.Set();
                    else visible?.Reset();
                };
            }
            win.RestorePanel();
        }
        void Exit()
        {
            quit = true;
            change.Set();
            Application.Exit();
        }
        if (first && Auto(true)) Save();
        void Listen() { Open(); win.Preferences(true); }
        UpdateWindow progress = null;
        bool installing = false, restartHidden = silent;
        ConfigureMenu(menu, Open, Exit, Auto, Listen);
        tray.ContextMenuStrip = menu;
        tray.MouseClick += (_, e) =>
        {
            if (e.Button != MouseButtons.Left) return;
            if (win?.PanelVisible == true) win.Conceal();
            else Open();
        };

        void Refresh()
        {
            if (status.StartsWith("Actif")) active?.Set();
            else active?.Reset();
            string msg = Brand.Name + " " + level + " % · " + StateLabel();
            tray.Text = msg[..Math.Min(62, msg.Length)];
            if (win?.PanelVisible == true) { win.Invalidate(); win.SyncPicker(); }
        }
        void Post(Action action)
        {
            try { if (!quit) context.Post(_ => { if (!quit) action(); }, null); }
            catch (InvalidOperationException) when (quit) { }
        }
        RefreshUi = () => Post(Refresh);
        Refresh();
        var wait = ThreadPool.RegisterWaitForSingleObject(show, (_, _) => Post(Open), null, Timeout.Infinite, false);
        var exitWait = ThreadPool.RegisterWaitForSingleObject(exitRequest, (_, _) => Post(Exit), null, Timeout.Infinite, true);
        void Resume(object sender, PowerModeChangedEventArgs e)
        {
            if (e.Mode == PowerModes.Resume) { InvalidateDevice(null); change.Set(); }
        }
        SystemEvents.PowerModeChanged += Resume;
        var worker = new Thread(Worker) { IsBackground = true, Name = "WASAPI" };
        worker.Start();
        try
        {
            if (!diagnostic) Updates.Start(() => Post(() =>
            {
                if (!Updates.Enabled) return;
                restartHidden = win?.PanelVisible != true;
                installing = true;
                Exit();
            }), percent => Post(() =>
            {
                if (percent < 0 || win?.PanelVisible != true)
                {
                    progress?.Dispose();
                    progress = null;
                    return;
                }
                if (progress == null || progress.IsDisposed)
                {
                    progress = new UpdateWindow();
                    progress.Show(win);
                }
                progress.Report(percent);
            }));
            if (!silent) Open();
            Application.Run();
        }
        finally
        {
            quit = true;
            RefreshUi = null;
            SystemEvents.PowerModeChanged -= Resume;
            wait.Unregister(null);
            exitWait.Unregister(null);
            change.Set();
            tray.Visible = false;
            Save();
            worker.Join(3000);

            progress?.Dispose();
            win?.Dispose();
        }
        // Hand off only after verification, UI disposal and audio shutdown.
        if (installing && !diagnostic && !worker.IsAlive)
        {
            single.Dispose();
            Updates.InstallReady(restartHidden,language);
        }
    }
}
