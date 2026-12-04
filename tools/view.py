#!/usr/bin/env python3
"""Dev tool: turn `shot` dumps into PNGs through the real web renderer.

    cargo run --release --example shot -- /tmp/shot "town - - 1" ...
    python3 tools/view.py /tmp/shot town [more names...]

Loads web/index.html in headless Chrome (no wasm: its boot fails quietly),
hands web/main.js the dumped textures, palette and sprite atlases through its
window.brodilka* hooks, and presents each dumped frame at the size `shot`
draws for (390 x 780 CSS pixels at 3x, art pixels 4 screen pixels wide).
Writes NAME.png next to the dump (and, with LOWDUMP=1 set, NAME.low.png: the
art-pixel frame as drawn, before the palette).
"""
import base64
import os
import sys
from playwright.sync_api import sync_playwright

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "web")


def main():
    shot = os.path.abspath(sys.argv[1])
    names = sys.argv[2:]
    with sync_playwright() as p:
        b = p.chromium.launch(
            executable_path="/usr/bin/google-chrome",
            args=["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
        )
        pg = b.new_page(viewport={"width": 390, "height": 780}, device_scale_factor=3)
        pg.on("console", lambda m: m.type == "error" and print("console:", m.text, file=sys.stderr))

        def route(r):
            u = r.request.url
            path = u.split("://", 1)[1].split("/", 1)[1].split("?")[0]
            if path.startswith("shot/"):
                f = os.path.join(shot, path[5:])
            elif path.endswith(".wasm"):
                return r.abort()
            else:
                f = os.path.join(ROOT, path or "index.html")
            if not os.path.exists(f):
                return r.fulfill(status=404, body="")
            ct = "text/html" if f.endswith(".html") else "text/css" if f.endswith(".css") else (
                "application/javascript" if f.endswith(".js") else "application/octet-stream")
            with open(f, "rb") as fh:
                r.fulfill(status=200, body=fh.read(), content_type=ct)

        pg.route("**/*", route)
        pg.goto("http://brodilka.local/index.html")
        pg.wait_for_timeout(300)
        pg.add_style_tag(content="#loading,#create,#hud,.gump,#ui{display:none!important}")
        pg.evaluate(
            """async () => {
          const get = async (n) => new Uint8Array(await (await fetch('shot/' + n)).arrayBuffer());
          const meta = await (await fetch('shot/tex.json')).json();
          const texs = [];
          for (let i = 0; i < meta.length; i++) texs.push({ w: meta[i][0], h: meta[i][1], data: await get('tex' + i + '.rgba') });
          brodilkaInitArt(texs, await get('pal.bin'));
          const list = await (await fetch('shot/atlases.txt')).text();
          for (const l of list.split('\\n')) {
            if (!l.trim()) continue;
            const [id, w, h] = l.split(' ').map(Number);
            brodilkaAddAtlas(id, w, h, await get('atlas' + id + '.rgba'));
          }
          // the sizes `shot` draws for: art pixels 4 device pixels wide
          dpr = 3; canvas.width = 1170; canvas.height = 2340;
          canvas.style.width = '390px'; canvas.style.height = '780px';
          artK = 4; pix = 4 / 3;
        }"""
        )
        for n in names:
            pg.evaluate(
                """async (n) => {
              const c = await (await fetch('shot/' + n + '.cmd')).arrayBuffer();
              const s = new Uint8Array(await (await fetch('shot/' + n + '.str')).arrayBuffer());
              chunks.clear();
              brodilkaPresent(new Uint32Array(c), new Float32Array(c), s);
            }""",
                n,
            )
            pg.screenshot(path=os.path.join(shot, n + ".png"))
            if os.environ.get("LOWDUMP"):
                # the frame before the palette: what tools/palette.py fits to
                url = pg.evaluate("() => low.toDataURL('image/png')")
                with open(os.path.join(shot, n + ".low.png"), "wb") as fh:
                    fh.write(base64.b64decode(url.split(",", 1)[1]))
            print(os.path.join(shot, n + ".png"))
        b.close()


if __name__ == "__main__":
    main()
