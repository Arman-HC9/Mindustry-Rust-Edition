"""Generate the GL20/GL30 trait impls of backend-sdl (SdlGL20.java / SdlGL30.java delegate every call to SDLGL)."""
import re,sys
import os
root=os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),'')
sdlgl=open(root+'arc/backend-sdl/src/backend/sdl/jni/sdlgl.rs').read()
sfns={}
for m in re.finditer(r'pub fn (gl\w+)\(([^)]*)\)',sdlgl):
    params=[p.strip() for p in re.split(r',\s*(?![^<]*>)',m.group(2)) if p.strip()]
    sfns[m.group(1).replace('_','').lower()]=(m.group(1),[p.split(': ',1)[1] for p in params])
def gen(trait_file):
    src=open(root+'arc/arc-core/src/graphics/'+trait_file).read()
    body=src[src.index('pub trait'):]
    out=[]
    for m in re.finditer(r'\n    fn (gl_\w+)\(&mut self(?:, )?([^)]*)\)( -> [^{]+)? \{',body):
        name,params,ret=m.group(1),m.group(2),(m.group(3) or '').strip()
        ps=[p.strip() for p in re.split(r',\s*(?![^<]*>)',params) if p.strip()]
        key=name.replace('_','').lower()
        sname,stypes=sfns[key]
        args=[]
        for p,st in zip(ps,stypes):
            n,t=p.split(': ',1)
            if st.startswith('Option<') and not t.startswith('Option<'): args.append(f'Some({n})')
            else: args.append(n)
        r=f' {ret}' if ret else ''
        out.append(f'            fn {name}(&mut self{", " if ps else ""}{", ".join(ps)}){r} {{\n                SDLGL::{sname}({", ".join(args)})\n            }}')
    return '\n\n'.join(out)
which=sys.argv[1]
print(gen('gl20.rs' if which=='20' else 'gl30.rs'))
