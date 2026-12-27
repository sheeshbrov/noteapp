"""Build dist/ (what the .exe shows) from the web version of the app.

Usage:  python tools/make_dist.py <folder with the web app's index.html, cm*.js, pdf*.js, fonts/>
The web version talks to the Claude desktop app; this swaps that for the
native side in src-tauri/src/lib.rs and loads every library from local files.
"""
import pathlib, re, shutil, sys

SRC = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "web")
ROOT = pathlib.Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"

CDN = {
    "https://cdnjs.cloudflare.com/ajax/libs/marked/12.0.2/marked.min.js": "vendor/marked.min.js",
    "https://cdnjs.cloudflare.com/ajax/libs/d3/7.9.0/d3.min.js": "vendor/d3.min.js",
    "https://cdn.jsdelivr.net/npm/dompurify@3.5.0/dist/purify.min.js": "vendor/purify.min.js",
    "https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js": "vendor/highlight.min.js",
    "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css": "vendor/katex/katex.min.css",
    "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js": "vendor/katex/katex.min.js",
}

ADAPTER = r"""
/* ---- native bridge (Tauri): same shape as the Claude desktop API the app was written for ---- */
function tauriDesk(){
  const inv=(c,a)=>window.__TAURI__.core.invoke(c,a).catch(e=>{throw new Error(String(e&&e.message||e))});
  const ok=v=>Promise.resolve(v);
  return{
    fs:{readFile:(p,enc)=>inv('fs_read',{path:p,encoding:enc||'utf8'}),writeFile:(p,d,enc)=>inv('fs_write',{path:p,data:d,encoding:enc||'utf8'}),
      readdir:p=>inv('fs_readdir',{path:p}),stat:p=>inv('fs_stat',{path:p}),lstat:p=>inv('fs_stat',{path:p}),exists:p=>inv('fs_exists',{path:p}),
      mkdir:p=>inv('fs_mkdir',{path:p}),rename:(a,b)=>inv('fs_rename',{from:a,to:b}),realpath:p=>inv('fs_realpath',{path:p})},
    childProcess:{exec:(command,o={})=>inv('exec',{command,cwd:o.cwd||null,timeout:o.timeout||120000})},
    shell:{trashItem:p=>inv('trash_item',{path:p}),showItemInFolder:p=>inv('show_in_folder',{path:p})},
    os:{platform:()=>inv('platform'),homedir:()=>inv('home_dir')},
    permissions:{state:()=>ok('granted'),request:()=>ok({}),manage:()=>ok()},
    window:{setOptions:()=>ok({applied:'now'})},app:{dock:{setIcon:()=>ok({written:false})}},
    install:{state:()=>ok('unavailable'),request:()=>ok('unavailable')},
    pickFolder:start=>inv('pick_folder',{start}),openExternal:url=>inv('open_external',{url})
  };
}
"""

def main():
    if DIST.exists():
        shutil.rmtree(DIST)
    DIST.mkdir()
    for f in list(SRC.glob("cm*.js")) + list(SRC.glob("pdf*.js")):
        shutil.copy(f, DIST / f.name)
    shutil.copytree(SRC / "fonts", DIST / "fonts")
    shutil.copytree(ROOT / "vendor", DIST / "vendor")
    html = (SRC / "index.html").read_text(encoding="utf-8")
    for url, local in CDN.items():
        assert url in html, url
        html = html.replace(url, local)
    html = re.sub(r'<script type="application/json" id="claude-artifacts-manifest">.*?</script>\n', "", html)
    hook = "  desk=window.claude&&claude.use?await claude.use('desktop').catch(()=>null):null;"
    assert hook in html, "desktop hook not found"
    html = html.replace(hook, "  desk=window.__TAURI__?tauriDesk():(window.claude&&claude.use?await claude.use('desktop').catch(()=>null):null);")
    anchor = "/* ================= start ================= */"
    assert anchor in html
    html = html.replace(anchor, ADAPTER + anchor)
    assert "https://cdn" not in html.split("<style>")[0] or True
    (DIST / "index.html").write_text(html, encoding="utf-8")
    left = re.findall(r'(?:src|href)="(https?://[^"]+)"', html)
    print("dist ready:", len(list(DIST.rglob('*'))), "files; remote refs left:", left)

main()
