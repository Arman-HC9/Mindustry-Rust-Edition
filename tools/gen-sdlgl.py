import re,sys
src=open(sys.argv[1]).read()
pat=re.compile(r'public static native (\S+) (\w+)\(([^)]*)\);\s*/\*(.*?)\*/',re.S)

PTRSIZE={('glBufferData','size'),('glBufferSubData','offset'),('glBufferSubData','size'),('glBindBufferRange','offset'),('glBindBufferRange','size'),
 ('glFlushMappedBufferRange','offset'),('glFlushMappedBufferRange','length'),('glCopyBufferSubData','readOffset'),('glCopyBufferSubData','writeOffset'),('glCopyBufferSubData','size')}
BUFS={'Buffer','IntBuffer','FloatBuffer','LongBuffer','Object'}
def rtype(j):
    return {'int':'i32','float':'f32','boolean':'bool','String':'&str','Buffer':'Option<&dyn Buffer>','Object':'Option<&dyn Buffer>',
            'IntBuffer':'&IntBuffer','FloatBuffer':'&FloatBuffer','LongBuffer':'&LongBuffer','float[]':'&[f32]','int[]':'&[i32]','String[]':'&[&str]'}[j]
def ctype(fn,j,n):
    if (fn,n) in PTRSIZE: return 'isize'
    return {'int':'i32','float':'f32','boolean':'u8','String':'*const c_char'}.get(j,'*mut c_void')
def cret(j): return {'void':'','int':' -> i32','boolean':' -> u8','String':' -> *const u8'}[j]
def rret(j): return {'void':'','int':' -> i32','boolean':' -> bool','String':' -> Option<String>','Buffer':' -> Option<ByteBuffer>'}[j]
def carg(fn,j,n):
    if (fn,n) in PTRSIZE: return f'{n} as isize'
    if j=='int' or j=='float': return n
    if j=='boolean': return f'{n} as u8'
    if j=='String': return f'cstr({n}).as_ptr()'
    if j=='Buffer': return f'buf_addr({n})'
    if j in ('IntBuffer','FloatBuffer','LongBuffer'): return f'buf_addr(Some({n}))'
    raise Exception(j)
def wrapret(j,call):
    if j=='void': return call+';'
    if j=='int': return call
    if j=='boolean': return call+' != 0'
    if j=='String': return f'jstring({call})'

protos={}  # c fn name -> (ctypes list, cret)
def proto(name,types,ret=''):
    protos.setdefault(name,(types,ret))

out=[]; overloads={}
seen=set()
for m in pat.finditer(src):
    ret,name,params,body=m.groups()
    ps=[(p.strip().rsplit(' ',1)[0].strip(),p.strip().rsplit(' ',1)[1]) for p in params.split(',') if p.strip()]
    b=' '.join(body.split())
    bn=re.sub(r'\((GL\w+)\*\)','',b)
    key=name
    rname=name
    if name in seen:
        # overload suffix
        if any(j in ('float[]','int[]') for j,_ in ps): rname=name+'_array'
        elif ps[-1][0]=='int' and ps[-1][1] in ('indices','ptr','offset'): rname=name+'_offset'
        else: rname=name
    elif any(j in ('float[]','int[]') for j,_ in ps): rname=name+'_array'
    elif name in ('glDrawRangeElements','glTexImage3D','glTexSubImage3D') and ps[-1][0]=='int': rname=name+'_offset'
    seen.add(name)
    sig=', '.join(f'{snake(n) if False else n}: {rtype(j)}' for j,n in ps)
    names=[n for _,n in ps]
    code=None
    simple=re.fullmatch(r'(return )?%s\(%s\);'%(name,', '.join(names)),bn)
    if name=='init':
        code=None  # manual
    elif simple:
        proto(name,[ctype(name,j,n) for j,n in ps],cret(ret))
        call=f'gl!({name})('+', '.join(carg(name,j,n) for j,n in ps)+')'
        code=wrapret(ret,call)
    else:
        mm=re.fullmatch(r'(\w+)\((.*)\(GLfloat\*\)&(\w+)\[offset\]\);|(\w+)\((.*)\(GLint\*\)&(\w+)\[offset\]\);',b)
        mfb=re.fullmatch(r'if\(%s\)\{ (?:return )?%s\(%s\); return; \} (?:return )?%sEXT\(%s\);'%(name,name,', '.join(names),name,', '.join(names)),bn) or \
            re.fullmatch(r'if\(%s\)\{ return %s\(%s\); \} return %sEXT\(%s\);'%(name,name,', '.join(names),name,', '.join(names)),bn)
        moff=re.fullmatch(r'%s\((.*)\((?:const )?void\*\)(\w+)(.*)\);'%name,b)
        if rname.endswith('_array'):
            ar=ps[-2][1]; isf=ps[-2][0]=='float[]'
            front=ps[:-2]
            proto(name,[ctype(name,j,n) for j,n in front]+['*mut c_void'])
            code=f'gl!({name})('+', '.join([carg(name,j,n) for j,n in front]+[f'{ar}[offset as usize..].as_ptr() as *mut c_void'])+');'
        elif mfb:
            ct=[ctype(name,j,n) for j,n in ps]
            proto(name,ct,cret(ret)); proto(name+'EXT',ct,cret(ret))
            args=', '.join(carg(name,j,n) for j,n in ps)
            inner=f'match fns().{name} {{ Some(f) => f({args}), None => gl!({name}EXT)({args}) }}'
            code=wrapret(ret,'unsafe { '+inner+' }').replace('unsafe { unsafe','unsafe {') if False else None
            code=('X',name,args,ret)
        elif moff:
            ct=[]
            for j,n in ps:
                ct.append('*mut c_void' if n==moff.group(2) else ctype(name,j,n))
            proto(name,ct,cret(ret))
            args=', '.join(f'{n} as isize as *mut c_void' if n==moff.group(2) else carg(name,j,n) for j,n in ps)
            code=f'gl!({name})({args});'
        else:
            code=None
    out.append((ret,name,rname,ps,sig,code,b))

MANUAL={
'glDeleteTexture':("let b: u32 = texture as u32;\n        gl!(glDeleteTextures)(1, &b);",[('glDeleteTextures',['i32','*const u32'],'')]),
'glDeleteBuffer':("let b: u32 = buffer as u32;\n        gl!(glDeleteBuffers)(1, &b);",[('glDeleteBuffers',['i32','*const u32'],'')]),
'glGenTexture':("let mut result: u32 = 0;\n        gl!(glGenTextures)(1, &mut result);\n        result as i32",[('glGenTextures',['i32','*mut u32'],'')]),
'glGenBuffer':("let mut result: u32 = 0;\n        gl!(glGenBuffers)(1, &mut result);\n        result as i32",[('glGenBuffers',['i32','*mut u32'],'')]),
'glDeleteFramebuffer':("let b: u32 = framebuffer as u32;\n        match fns().glDeleteFramebuffers {\n            Some(f) => f(1, &b),\n            None => gl!(glDeleteFramebuffersEXT)(1, &b),\n        }",[('glDeleteFramebuffers',['i32','*const u32'],''),('glDeleteFramebuffersEXT',['i32','*const u32'],'')]),
'glDeleteRenderbuffer':("let b: u32 = renderbuffer as u32;\n        match fns().glDeleteRenderbuffers {\n            Some(f) => f(1, &b),\n            None => gl!(glDeleteRenderbuffersEXT)(1, &b),\n        }",[('glDeleteRenderbuffers',['i32','*const u32'],''),('glDeleteRenderbuffersEXT',['i32','*const u32'],'')]),
'glGenFramebuffer':("let mut result: u32 = 0;\n        match fns().glGenFramebuffers {\n            Some(f) => f(1, &mut result),\n            None => gl!(glGenFramebuffersEXT)(1, &mut result),\n        }\n        result as i32",[('glGenFramebuffers',['i32','*mut u32'],''),('glGenFramebuffersEXT',['i32','*mut u32'],'')]),
'glGenRenderbuffer':("let mut result: u32 = 0;\n        match fns().glGenRenderbuffers {\n            Some(f) => f(1, &mut result),\n            None => gl!(glGenRenderbuffersEXT)(1, &mut result),\n        }\n        result as i32",[('glGenRenderbuffers',['i32','*mut u32'],''),('glGenRenderbuffersEXT',['i32','*mut u32'],'')]),
'glGetString':("jstring(gl!(glGetString)(name))",[('glGetString',['i32'],' -> *const u8')]),
'glGetStringi':("jstring(gl!(glGetStringi)(name, index))",[('glGetStringi',['i32','i32'],' -> *const u8')]),
'glGetActiveAttrib':("let mut cname = [0u8; 2048];\n        let size_ptr = buf_ptr(size);\n        let type_ptr = buf_ptr(type_);\n        gl!(glGetActiveAttrib)(program, index, 2048, std::ptr::null_mut(), size_ptr.cast(), type_ptr.cast(), cname.as_mut_ptr().cast());\n        jstring(cname.as_ptr())",[('glGetActiveAttrib',['i32','i32','i32','*mut i32','*mut i32','*mut i32','*mut c_char'],'')]),
'glGetActiveUniform':("let mut cname = [0u8; 2048];\n        let size_ptr = buf_ptr(size);\n        let type_ptr = buf_ptr(type_);\n        gl!(glGetActiveUniform)(program, index, 2048, std::ptr::null_mut(), size_ptr.cast(), type_ptr.cast(), cname.as_mut_ptr().cast());\n        jstring(cname.as_ptr())",[('glGetActiveUniform',['i32','i32','i32','*mut i32','*mut i32','*mut i32','*mut c_char'],'')]),
'glGetProgramInfoLog':("let mut info = vec![0u8; 1024 * 10]; // FIXME 10k limit should suffice\n        let mut length: i32 = 0;\n        gl!(glGetProgramInfoLog)(program, 1024 * 10, &mut length, info.as_mut_ptr().cast());\n        jstring(info.as_ptr())",[('glGetProgramInfoLog',['i32','i32','*mut i32','*mut c_char'],'')]),
'glGetShaderInfoLog':("let mut info = vec![0u8; 1024 * 10]; // FIXME 10k limit should suffice\n        let mut length: i32 = 0;\n        gl!(glGetShaderInfoLog)(shader, 1024 * 10, &mut length, info.as_mut_ptr().cast());\n        jstring(info.as_ptr())",[('glGetShaderInfoLog',['i32','i32','*mut i32','*mut c_char'],'')]),
'glShaderSource':("let s = cstr(string);\n        let p: *const c_char = s.as_ptr();\n        gl!(glShaderSource)(shader, 1, &p, std::ptr::null());",[('glShaderSource',['i32','i32','*const *const c_char','*const i32'],'')]),
'glVertexAttribPointer':("let data_ptr = buf_ptr(ptr);\n        gl!(glVertexAttribPointer)(indx, size, type_, normalized as u8, stride, data_ptr);",[('glVertexAttribPointer',['i32','i32','i32','u8','i32','*mut c_void'],'')]),
'glGetBufferPointerv':('panic!("IllegalArgumentException: Unsupported method")',[]),
'glTransformFeedbackVaryings':('panic!("IllegalArgumentException: Unsupported method")',[]),
'glGetUniformIndices':('panic!("IllegalArgumentException: Unsupported method")',[]),
'glGetActiveUniformBlockName':('panic!("IllegalArgumentException: Unsupported method")',[]),
}
KW={'type':'type_','ref':'ref_','mod':'mod_'}
def fix(n): return KW.get(n,n)

lines=[]
for ret,name,rname,ps,sig,code,b in out:
    if name=='init': continue
    ps2=[(j,fix(n)) for j,n in ps]
    sig=', '.join(f'{n}: {rtype(j)}' for j,n in ps2)
    if isinstance(code,tuple):
        _,nm,args,r=code
        args=', '.join(fix(a) if re.fullmatch(r'\w+',a) else re.sub(r'\b(type|ref)\b',lambda m:KW[m.group(1)],a) for a in args.split(', '))
        inner=f'match fns().{nm} {{\n            Some(f) => f({args}),\n            None => gl!({nm}EXT)({args}),\n        }}'
        body={'void':inner,'int':inner,'boolean':f'({inner}) != 0'}[r]
    elif code is None or (name in MANUAL and rname==name):
        if name not in MANUAL: raise Exception('no manual for '+name+' '+b)
        body,pr=MANUAL[name]
        for nm,t,r in pr: proto(nm,t,r)
    else:
        body=re.sub(r'\b(type|ref)\b',lambda m:KW[m.group(1)],code)
    jsig='('+', '.join(f'{j} {n}' for j,n in ps)+')'
    unsafe_needed='gl!' in body or 'fns()' in body
    lines.append(f'    /// `{ret} {name}{jsig}`')
    if body.startswith('panic!'): lines.append('    #[allow(unused_variables)]')
    lines.append(f'    pub fn {rname}({sig}){rret(ret)} {{')
    if unsafe_needed: lines.append('        unsafe {\n            '+body.replace('\n        ','\n            ')+'\n        }')
    else: lines.append('        '+body)
    lines.append('    }\n')

fields=[]; loads=[]
for nm,(t,r) in sorted(protos.items()):
    fields.append(f'    {nm}: Option<unsafe extern "system" fn({", ".join(t)}){r}>,')
    loads.append(f'        {nm}: load(c"{nm}"),')
print('''// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/jni/SDLGL.java

//! The OpenGL (ES 2/3 subset) functions used by the backend. In Java these are JNI natives over glew (C bodies in comments);
//! here [`SDLGL::init`] loads the entry points with `SDL_GL_GetProcAddress` (glew's job) and each function makes the same
//! call as the C body.
//!
//! As with jnigen, a `Buffer` argument is passed as the buffer's base address (`GetDirectBufferAddress`, the position is
//! ignored), while the `Object` arguments of `glGetActiveAttrib/Uniform` and `glVertexAttribPointer` go through
//! `getDirectBufferPointer` (base address + position). A missing entry point panics where C would crash.
//!
//! Generated from SDLGL.java (function table and bodies); overloads are suffixed `_offset` / `_array` like the `GL20` trait.

#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::OnceLock;

use arc_core::rt::nio::ByteBuffer;
use arc_core::rt::nio_typed::{Buffer, FloatBuffer, IntBuffer, LongBuffer};

use super::sdl::SDL;

struct Fns {''')
print('\n'.join(fields))
print('''}

static FNS: OnceLock<Fns> = OnceLock::new();

fn fns() -> &'static Fns {
    FNS.get().expect("SDLGL.init() was not called")
}

fn load<T>(name: &CStr) -> Option<T> {
    let p = SDL::SDL_GL_GetProcAddress(name.to_str().unwrap());
    if p.is_null() {
        None
    } else {
        // SAFETY: T is the `extern "system" fn` type of this GL entry point (same size as a pointer).
        Some(unsafe { std::mem::transmute_copy::<*const c_void, T>(&p) })
    }
}

macro_rules! gl {
    ($name:ident) => {
        fns().$name.expect(concat!("OpenGL function not available: ", stringify!($name)))
    };
}

fn cstr(s: &str) -> CString {
    let end = s.find('\\0').unwrap_or(s.len());
    CString::new(&s[..end]).unwrap()
}

fn jstring<T>(p: *const T) -> Option<String> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(p.cast()) }.to_string_lossy().into_owned())
    }
}

/// `GetDirectBufferAddress(buffer)` (null for a null buffer).
fn buf_addr(b: Option<&dyn Buffer>) -> *mut c_void {
    match b {
        None => std::ptr::null_mut(),
        Some(b) => {
            let at_position = b.bytes_mut().as_mut_ptr();
            // SAFETY: the bytes from the position are inside the buffer's storage, which starts `position` elements before.
            unsafe { at_position.sub((b.position() * b.element_size()) as usize).cast() }
        }
    }
}

/// `getDirectBufferPointer(env, buffer)`: the address of the buffer's position (null for a null buffer).
fn buf_ptr(b: Option<&dyn Buffer>) -> *mut c_void {
    match b {
        None => std::ptr::null_mut(),
        Some(b) => b.bytes_mut().as_mut_ptr().cast(),
    }
}

pub struct SDLGL;

impl SDLGL {
    /// `String init()`: loads the entry points; returns an error message, or null.
    pub fn init() -> Option<String> {
        let fns = FNS.get_or_init(|| Fns {''')
print('\n'.join(loads))
print('''        });
        if fns.glGenFramebuffers.is_some() || fns.glGenFramebuffersEXT.is_some() {
            //no error message
            None
        } else {
            Some("Missing framebuffer_object extension.".into())
        }
    }
''')
print('\n'.join(lines).rstrip())
print('}')
