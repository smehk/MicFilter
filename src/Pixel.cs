using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Collections.Generic;

partial class Host
{
    static class Pixel
    {
        // First byte is the glyph width, followed by row masks, most significant pixel first.
        static readonly Dictionary<char, byte[]> Glyphs = new()
        {
            ['M'] = new byte[] { 5, 17,27,21,21,17,17,17 },
            ['i'] = new byte[] { 1, 1,0,1,1,1,1,1 },
            ['c'] = new byte[] { 4, 0,0,7,8,8,8,7 },
            ['F'] = new byte[] { 5, 31,16,16,30,16,16,16 },
            ['l'] = new byte[] { 2, 3,1,1,1,1,1,1 },
            ['t'] = new byte[] { 4, 0,4,15,4,4,4,3 },
            ['e'] = new byte[] { 4, 0,0,6,9,15,8,7 },
            ['r'] = new byte[] { 4, 0,0,11,12,8,8,8 },
            ['A'] = new byte[] { 5, 14,17,17,31,17,17,17 },
            ['C'] = new byte[] { 5, 15,16,16,16,16,16,15 },
            ['D'] = new byte[] { 5, 30,17,17,17,17,17,30 },
            ['E'] = new byte[] { 5, 31,16,16,30,16,16,31 },
            ['G'] = new byte[] { 5, 15,16,16,23,17,17,15 },
            ['I'] = new byte[] { 3, 7,2,2,2,2,2,7 },
            ['L'] = new byte[] { 5, 16,16,16,16,16,16,31 },
            ['N'] = new byte[] { 5, 17,25,21,19,17,17,17 },
            ['P'] = new byte[] { 5, 30,17,17,30,16,16,16 },
            ['R'] = new byte[] { 5, 30,17,17,30,20,18,17 },
            ['S'] = new byte[] { 5, 15,16,16,14,1,1,30 },
            ['T'] = new byte[] { 5, 31,4,4,4,4,4,4 },
            ['W'] = new byte[] { 5, 17,17,17,21,21,21,10 },
            ['a'] = new byte[] { 4, 0,0,14,1,7,9,7 },
            ['b'] = new byte[] { 4, 8,8,14,9,9,9,14 },
            ['d'] = new byte[] { 4, 1,1,7,9,9,9,7 },
            ['f'] = new byte[] { 4, 3,4,14,4,4,4,4 },
            ['g'] = new byte[] { 4, 0,0,7,9,9,9,7,1,14 },
            ['h'] = new byte[] { 4, 8,8,14,9,9,9,9 },
            ['j'] = new byte[] { 3, 1,0,1,1,1,1,1,1,6 },
            ['k'] = new byte[] { 4, 8,8,9,10,12,10,9 },
            ['m'] = new byte[] { 5, 0,0,26,21,21,21,21 },
            ['n'] = new byte[] { 4, 0,0,14,9,9,9,9 },
            ['o'] = new byte[] { 4, 0,0,6,9,9,9,6 },
            ['p'] = new byte[] { 4, 0,0,14,9,9,9,14,8,8 },
            ['s'] = new byte[] { 4, 0,0,7,8,6,1,14 },
            ['u'] = new byte[] { 4, 0,0,9,9,9,9,7 },
            ['v'] = new byte[] { 5, 0,0,17,17,17,10,4 },
            ['w'] = new byte[] { 5, 0,0,17,17,21,21,10 },
            ['x'] = new byte[] { 5, 0,0,17,10,4,10,17 },
            ['y'] = new byte[] { 4, 0,0,9,9,9,9,7,1,14 },
            ['z'] = new byte[] { 4, 0,0,15,1,6,8,15 },
            ['B'] = new byte[] { 5, 30,17,17,30,17,17,30 },
            ['H'] = new byte[] { 5, 17,17,17,31,17,17,17 },
            ['J'] = new byte[] { 5, 7,1,1,1,1,17,14 },
            ['K'] = new byte[] { 5, 17,18,20,24,20,18,17 },
            ['O'] = new byte[] { 5, 14,17,17,17,17,17,14 },
            ['Q'] = new byte[] { 5, 14,17,17,17,21,18,13 },
            ['U'] = new byte[] { 5, 17,17,17,17,17,17,14 },
            ['V'] = new byte[] { 5, 17,17,17,17,17,10,4 },
            ['X'] = new byte[] { 5, 17,17,10,4,10,17,17 },
            ['Y'] = new byte[] { 5, 17,17,10,4,4,4,4 },
            ['Z'] = new byte[] { 5, 31,1,2,4,8,16,31 },
            ['q'] = new byte[] { 4, 0,0,7,9,9,9,7,1,1 },
            ['ı'] = new byte[] { 1, 0,0,1,1,1,1,1 },
            ['?'] = new byte[] { 5, 14,17,1,2,4,0,4 },
            ['-'] = new byte[] { 3, 0,0,0,7,0,0,0 },
            ['.'] = new byte[] { 1, 0,0,0,0,0,0,1 },
            ['é'] = new byte[] { 4, 2,4,6,9,15,8,7 },
            ['è'] = new byte[] { 4, 4,2,6,9,15,8,7 },
            ['ê'] = new byte[] { 4, 6,9,6,9,15,8,7 },
            ['ë'] = new byte[] { 4, 9,0,6,9,15,8,7 },
            ['à'] = new byte[] { 4, 4,2,14,1,7,9,7 },
            ['á'] = new byte[] { 4, 2,4,14,1,7,9,7 },
            ['â'] = new byte[] { 4, 6,9,14,1,7,9,7 },
            ['ä'] = new byte[] { 4, 9,0,14,1,7,9,7 },
            ['ã'] = new byte[] { 4, 5,10,14,1,7,9,7 },
            ['í'] = new byte[] { 2, 1,2,1,1,1,1,1 },
            ['ì'] = new byte[] { 3, 4,2,1,1,1,1,1 },
            ['î'] = new byte[] { 4, 6,9,1,1,1,1,1 },
            ['ï'] = new byte[] { 4, 9,0,1,1,1,1,1 },
            ['ó'] = new byte[] { 4, 2,4,6,9,9,9,6 },
            ['ò'] = new byte[] { 4, 4,2,6,9,9,9,6 },
            ['ô'] = new byte[] { 4, 6,9,6,9,9,9,6 },
            ['ö'] = new byte[] { 4, 9,0,6,9,9,9,6 },
            ['õ'] = new byte[] { 4, 5,10,6,9,9,9,6 },
            ['ú'] = new byte[] { 4, 2,4,9,9,9,9,7 },
            ['ù'] = new byte[] { 4, 4,2,9,9,9,9,7 },
            ['û'] = new byte[] { 4, 6,9,9,9,9,9,7 },
            ['ü'] = new byte[] { 4, 9,0,9,9,9,9,7 },
            ['ç'] = new byte[] { 4, 0,0,7,8,8,8,7,2,4 },
            ['ş'] = new byte[] { 4, 0,0,7,8,6,1,14,2,4 },
            ['ğ'] = new byte[] { 4, 9,6,7,9,9,9,7,1,14 },
            ['ñ'] = new byte[] { 4, 5,10,14,9,9,9,9 },
            ['İ'] = new byte[] { 3, 7,2,2,2,2,2,7 },
        };

        static byte[] Glyph(char ch) => Glyphs.TryGetValue(ch, out var glyph) ? glyph : Glyphs['?'];

        public static void Text(Graphics g, string text, Rectangle rect, Color color, float scale)
        {
            if (string.IsNullOrEmpty(text) || rect.Width <= 0 || rect.Height <= 0) return;
            int columns = -1;
            foreach (char ch in text) columns += ch == ' ' ? 3 : Glyph(ch)[0] + 1;
            float cell = Math.Min(2 * scale, Math.Min(rect.Width / (float)columns, rect.Height / 9f));
            var area = new Rectangle(rect.Left, rect.Top + (rect.Height - Round(cell * 9)) / 2, Round(columns * cell), Round(9 * cell));
            using var brush = new SolidBrush(color);
            var state = g.Save();
            g.SmoothingMode = SmoothingMode.None;
            int cursor = 0;
            foreach (char ch in text)
            {
                if (ch == ' ') { cursor += 3; continue; }
                byte[] data = Glyph(ch);
                for (int row = 1; row < data.Length; row++)
                    for (int j = 0; j < data[0]; j++)
                        if ((data[row] & (1 << (data[0] - j - 1))) != 0)
                            Block(g, brush, area, columns, 9, cursor + j, row - 1, 1, 1);
                cursor += data[0] + 1;
            }
            g.Restore(state);
        }

        static int Round(float value) => (int)MathF.Floor(value + .5f);
        static void Block(Graphics g, Brush b, Rectangle r, int cols, int rows, float x, float y, int w, int h)
        {
            int left = Round(r.Width * x / cols), top = Round(r.Height * y / rows);
            int width = Round(r.Width * (x + w) / cols) - left;
            int height = Round(r.Height * (y + h) / rows) - top;
            if (width > 0 && height > 0) g.FillRectangle(b, r.Left + left, r.Top + top, width, height);
        }

        // Sprite in 32 x 40 design units. Each group of four bytes is x, y, width, height.
        static readonly int[] Ink = { 0xfaf6eb, 0x0c0d0f, 0x0c0d0f, 0x44464a, 0x67696d, 0x646669, 0x9b9b99, 0x0c0d0f, 0xfaf6eb, 0x0b0b0e, 0xffffff };
        static readonly byte[][] Layers =
        {
            new byte[] { 3,19,3,6,  26,19,3,6,  3,25,5,1,  24,25,5,1,  5,26,3,2,  24,26,3,2,  5,28,6,1,  21,28,6,1,  7,29,4,1,  21,29,4,1,  7,30,18,1,  10,31,12,2,  14,33,4,4,  9,37,14,3 },
            new byte[] { 12,0,8,1,  9,1,14,2,  7,3,18,3,  6,6,20,16,  7,22,18,3,  9,25,14,2,  12,27,8,1 },
            new byte[] { 12,2,8,1,  9,3,14,3,  8,6,16,16,  9,22,14,2,  12,24,8,2 },
            new byte[] { 8,23,1,2,  9,25,3,1,  20,25,3,1,  12,26,8,1,  15,33,2,4,  9,38,14,1 },
            new byte[] { 12,0,8,1,  9,2,3,1,  7,4,2,2,  12,4,3,1,  10,5,2,2,  2,18,4,4,  26,18,4,4 },
            new byte[] { 15,4,2,1,  9,7,1,3,  22,19,1,3,  20,22,2,1,  17,23,3,1 },
            new byte[] { 13,9,7,1,  13,10,9,1,  10,11,12,1,  10,12,14,1,  8,13,16,2,  10,15,14,1,  10,16,12,1,  13,17,9,1,  13,18,7,1 },
            new byte[] { 14,10,6,1,  11,11,11,2,  9,13,14,2,  11,15,11,2,  14,17,6,1 },
            new byte[] { 14,11,6,1,  12,12,9,1,  10,13,12,2,  12,15,9,1,  14,16,6,1 },
            new byte[] { 15,11,3,1,  14,12,5,4,  15,16,3,1 },
            new byte[] { 17,12,1,1 },
        };

        static Color RGB(int hex) => Color.FromArgb(hex | unchecked((int)0xff000000));

        public static void Logo(Graphics g, Rectangle rect, float x = 0, float y = 0)
        {
            var state = g.Save();
            g.SmoothingMode = SmoothingMode.None;
            using var brush = new SolidBrush(RGB(Ink[0]));
            if (rect.Height == 16 && x == 0 && y == 0)
            {
                // Optical correction at tray size: keep a symmetric eye and ivory stand.
                string[] rows = {
                    "....====....", "...++++++...", "..+=++++++..", "..++++++++..",
                    "..+++##+++..", "..++#++#++..", "..+++##+++..", "=.++++++++.=",
                    "#.++++++++.#", "#..++++++..#", ".#..++++..#.", "..#......#..",
                    "...######...", ".....##.....", ".....##.....", "...######..."
                };
                for (int row = 0; row < 16; row++)
                    for (int col = 0; col < 12; col++)
                        if (rows[row][col] != '.')
                        {
                            brush.Color = RGB(Ink[rows[row][col] switch { '#' => 0, '=' => 4, _ => 2 }]);
                            Block(g, brush, rect, 12, 16, col, row, 1, 1);
                        }
                g.Restore(state);
                return;
            }
            // Only the pupil and its highlight move.
            float sx=rect.Width/32f, sy=rect.Height/40f;
            int pupilX=(int)MathF.Round(x*2.5f*sx);
            int pupilY=(int)MathF.Round(y*1.15f*sy);
            for (int i = 0; i < Layers.Length; i++)
            {
                if(i==9)rect.Offset(pupilX,pupilY);
                if (rect.Height < 40 && i == 10) continue;
                if (rect.Height <= 24 && (i is 3 or 4 or 5 or 6 or 7 or 10)) continue;
                brush.Color = RGB(Ink[i]);
                byte[] data = Layers[i];
                for (int j = 0; j < data.Length; j += 4)
                    Block(g, brush, rect, 32, 40, data[j], data[j + 1], data[j + 2], data[j + 3]);
            }
            g.Restore(state);
        }

        const int White = 0xfffaf1, Red = 0xe52c43, Blue = 0x214894, Yellow = 0xffcb2c;
        static int FlagColor(string code, int x, int y)
        {
            double a = x - 11.5, b = y - 7.5, u = Math.Abs(a), v = Math.Abs(b), d = Math.Abs(u * 2 / 3 - v);
            switch (code)
            {
                case "it": return x < 8 ? 0x03956b : x < 16 ? White : Red;
                case "de": return y < 5 ? 0x101117 : y < 11 ? Red : Yellow;
                case "es": return y < 4 || y > 11 ? Red : x is >= 5 and <= 8 && y is >= 6 and <= 9 ? x == 7 && y == 8 ? White : 0xba2831 : Yellow;
                case "en": return u < 2 || v < 2 ? Red : u < 3 || v < 3 ? White : d < .75 ? Red : d < 2 ? White : 0x193574;
                case "pt": return a*a + b*b < 14 ? Math.Floor(a*.3) == y-8 ? White : Blue : u + 1.6*v < 11 ? Yellow : 0x00965c;
                case "tr":
                    a = x - 9;
                    return (a*a + b*b < 30 && (a-2)*(a-2) + b*b > 16) || (x == 16 && v < 2.2) ||
                           (Math.Abs(x-16) < 3 && y == 7) || (Math.Abs(x-16) == 1 && y == 9) ? White : 0xe31635;
                default: return x < 8 ? Blue : x < 16 ? White : Red;
            }
        }

        public static void Flag(Graphics g, Rectangle rect, string code)
        {
            var state = g.Save();
            g.SmoothingMode = SmoothingMode.None;
            using var brush = new SolidBrush(Color.White);
            for (int y = 0; y < 16; y++)
                for (int x = 0; x < 24;)
                {
                    int color = FlagColor(code, x, y), end = x + 1;
                    while (end < 24 && FlagColor(code, end, y) == color) end++;
                    brush.Color = RGB(color);
                    Block(g, brush, rect, 24, 16, x, y, end - x, 1);
                    x = end;
                }
            g.Restore(state);
        }
    }
}
