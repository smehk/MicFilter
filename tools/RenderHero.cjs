// Optional offline regeneration with Node, playwright-core and Edge.
// The Windows installer consumes these bitmaps without a browser or JS runtime.
const { chromium } = require('playwright-core');
const { writeFileSync } = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const root = path.resolve(__dirname, '..');

async function render() {
    const browser = await chromium.launch({channel:'msedge', headless:true,
        args:['--disable-background-networking']});
    try {
        const page = await browser.newPage({reducedMotion:'reduce', offline:true});
        await page.route(/^https?:/, request => request.abort());
        await page.goto(pathToFileURL(path.join(root, 'docs/installation/MicFilter-v2.html')).href);
        await page.waitForFunction(() => drawn && document.querySelector('.title img').naturalWidth);
        const images = await page.evaluate(() => {
            function make(width, height) {
                const canvas = document.createElement('canvas');
                canvas.width = width;
                canvas.height = height;
                const g = canvas.getContext('2d');
                g.fillStyle = '#1b1c1f';
                g.fillRect(0, 0, width, height);
                return g;
            }
            function bitmap(g) {
                // Bottom-up, 24-bit BGR with DWORD-aligned rows.
                const {width, height} = g.canvas;
                const stride = (width * 3 + 3) & ~3;
                const bytes = new Uint8Array(54 + stride*height);
                const view = new DataView(bytes.buffer);
                const rgba = g.getImageData(0, 0, width, height).data;
                for (const [index,value] of [[0,0x4d42],[2,bytes.length],[10,54],[14,40],
                      [18,width],[22,height],[26,0x180001],[34,stride*height]])
                    view.setUint32(index,value,true);
                for(let y=0;y<height;y++){
                    let dst = 54 + stride*(height-y-1);
                    let src = 4*width*y;
                    for(let x=0;x<width;x++,src+=4) {
                        bytes[dst++] = rgba[src+2];
                        bytes[dst++] = rgba[src+1];
                        bytes[dst++] = rgba[src];
                    }
                }
                let binary = '';
                for (let i = 0; i < bytes.length; i += 32768)
                    binary += String.fromCharCode(...bytes.subarray(i, i+32768));
                return btoa(binary);
            }
            const logo = make(32,32);
            const image = document.querySelector('.title img');
            const scale = 32 / Math.max(image.naturalWidth, image.naturalHeight);
            const w = image.naturalWidth * scale, h = image.naturalHeight * scale;
            logo.imageSmoothingEnabled = false;
            logo.drawImage(image, (32-w)/2, (32-h)/2, w, h);

            const sheet = make(456*4,304*8);
            for (let i=0;i<32;i++) {
                // Sample every 100 ms, including a fully closed eyelid at 2580 ms.
                drawFrame(i*100+80);
                sheet.save();
                sheet.translate(i%4*456,Math.floor(i/4)*304);
                sheet.drawImage(scene,0,0,456,304);
                // The native installer draws the pupil at (284,144) with pointer tracking.
                sheet.fillStyle = '#fff1d1';
                sheet.fillRect(279,140,11,8);
                sheet.fillRect(277,142,15,4);
                sheet.restore();
            }
            return {logo:bitmap(logo),hero:bitmap(sheet)};
        });
        for (const [name,data] of Object.entries(images))
            writeFileSync(path.join(root,'installer',name+'.bmp'),Buffer.from(data,'base64'));
    } finally {
        await browser.close();
    }
}
render().catch(error => { console.error(error); process.exitCode = 1; });
