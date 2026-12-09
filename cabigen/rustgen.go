package main

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

// generateRustCrate emits the mechanically faithful Rust layer.  It deliberately
// keeps ABI declarations separate from handwritten ergonomic adapters: the
// generated modules can be regenerated whenever the Go API changes without
// overwriting user code.
func generateRustCrate(out string, mods map[string][]FileSpec) error {
	rd := filepath.Join(out, "rust")
	if err := os.MkdirAll(filepath.Join(rd, "src"), 0o755); err != nil {
		return err
	}
	var crates []string
	for pkg, files := range mods {
		name := pkg
		if name == "llb" {
			name = "llb"
		}
		crates = append(crates, name)
		cd := filepath.Join(rd, name)
		if err := os.MkdirAll(filepath.Join(cd, "src"), 0o755); err != nil {
			return err
		}
		var lib bytes.Buffer
		lib.WriteString("//! Generated Rust bindings for the Go package.\n#![allow(non_camel_case_types, non_snake_case, dead_code)]\n\n")
		lib.WriteString("use std::ffi::{c_char, c_void};\n\n")
		lib.WriteString("#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct Handle(pub u64);\n")
		lib.WriteString("impl Handle { pub const fn raw(self) -> u64 { self.0 } }\n")
		lib.WriteString("pub trait HandleValue { fn raw(&self) -> u64; }\n\n")
		lib.WriteString("pub type AbiResult<T> = std::result::Result<T, Handle>;\n\n")
		lib.WriteString("mod support;\npub use support::{Error, AbiString, Result};\npub(crate) use support::Error as AbiError;\n\n")
		if name == "llb" {
			lib.WriteString("pub mod api;\n")
		}
		seen := map[string]bool{}
		for _, fs := range files {
			mod := strings.TrimSuffix(fs.OutFile, ".go")
			mod = strings.ReplaceAll(mod, "-", "_")
			declMod := mod
			if mod == "async" {
				declMod = "r#async"
			}
			lib.WriteString(fmt.Sprintf("pub mod %s;\n", declMod))
			for _, f := range fs.Funcs {
				if f.IsMethod && !seen[f.RecvType] {
					lib.WriteString(fmt.Sprintf("#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct %s(pub Handle);\n", f.RecvType))
					lib.WriteString(fmt.Sprintf("impl HandleValue for %s { fn raw(&self) -> u64 { self.0.raw() } }\n", f.RecvType))
					if f.RecvType == "Output" || f.RecvType == "Vertex" {
						lib.WriteString(fmt.Sprintf("pub trait %sLike: HandleValue {}\nimpl %sLike for %s {}\n", f.RecvType, f.RecvType, f.RecvType))
					}
					seen[f.RecvType] = true
				}
			}
		}
		if name == "llb" || name == "sourceresolver" {
			lib.WriteString("pub mod interop;\n")
		}
		if err := os.WriteFile(filepath.Join(cd, "src/lib.rs"), lib.Bytes(), 0o644); err != nil {
			return err
		}
		prefix := "llb_" + name
		if name == "llb" {
			prefix = "llb"
		}
		support := fmt.Sprintf(`//! Shared handwritten safety and ownership helpers for generated bindings.
use std::ffi::{c_char, CStr, CString, NulError};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error { pub message: String }
impl Error { pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } } }
impl fmt::Display for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) } }
impl std::error::Error for Error {}
impl From<NulError> for Error { fn from(error: NulError) -> Self { Self::new(error.to_string()) } }
pub type Result<T> = std::result::Result<T, Error>;

unsafe extern "C" {
    fn %s_handle_free(handle: u64);
    fn %s_string_free(value: *mut c_char);
    fn %s_error_string(error: u64) -> *mut c_char;
}
pub fn error_from_handle(raw: u64) -> Error {
    if raw == 0 { return Error::new("unknown Go error"); }
    unsafe {
        let ptr = %s_error_string(raw);
        let text = if ptr.is_null() { "unknown Go error".to_owned() } else {
            let value = CStr::from_ptr(ptr).to_string_lossy().into_owned();
            %s_string_free(ptr);
            value
        };
        %s_handle_free(raw);
        Error::new(text)
    }
}
pub fn result_handle(raw: u64, error: u64, what: &'static str) -> Result<crate::Handle> {
    if error != 0 { return Err(error_from_handle(error)); }
    if raw == 0 { return Err(Error::new(format!("Go returned a null {what} handle"))); }
    Ok(crate::Handle(raw))
}
pub fn result_value<T>(value: T, error: u64) -> Result<T> {
    if error != 0 { Err(error_from_handle(error)) } else { Ok(value) }
}
pub fn handles(values: &[crate::Handle]) -> (*const u64, i64) { if values.is_empty() { (std::ptr::null(), 0) } else { (values.as_ptr().cast(), values.len() as i64) } }
pub fn bytes(value: &[u8]) -> (*const std::ffi::c_void, i64) { (value.as_ptr().cast(), value.len() as i64) }
pub fn cstring_arg(value: &str) -> std::result::Result<CString, NulError> { CString::new(value) }

pub struct AbiString { ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char) }
impl AbiString {
    pub unsafe fn from_raw(ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char)) -> Option<Self> { (!ptr.is_null()).then_some(Self { ptr, free }) }
    pub fn to_string_lossy(&self) -> String { unsafe { CStr::from_ptr(self.ptr).to_string_lossy().into_owned() } }
}
impl Drop for AbiString { fn drop(&mut self) { unsafe { (self.free)(self.ptr) } } }
pub fn cstring(value: &str) -> std::result::Result<CString, NulError> { CString::new(value) }
pub fn bytes_args(value: &[u8]) -> (*const std::ffi::c_void, i64) { (value.as_ptr().cast(), value.len() as i64) }

`, prefix, prefix, prefix, prefix, prefix, prefix)
		if err := os.WriteFile(filepath.Join(cd, "src", "support.rs"), []byte(strings.TrimRight(support, "\n")+"\n"), 0o644); err != nil {
			return err
		}
		cargo := fmt.Sprintf("[package]\nname = \"lumet-%s\"\nversion = \"0.1.0\"\nedition = \"2021\"\n", name)
		if name == "llb" {
			cargo += "\n[dependencies]\nprost = \"0.14\"\nsolver = { path = \"/Users/sai/vscode/llb-rs/crates/solver\" }\n"
		}
		if err := os.WriteFile(filepath.Join(cd, "Cargo.toml"), []byte(cargo), 0o644); err != nil {
			return err
		}
		if name == "llb" || name == "sourceresolver" {
			if err := os.WriteFile(filepath.Join(cd, "src", "interop.rs"), []byte(rustInterop(name)), 0o644); err != nil {
				return err
			}
		}
		for _, fs := range files {
			mod := strings.TrimSuffix(fs.OutFile, ".go")
			mod = strings.ReplaceAll(mod, "-", "_")
			var b bytes.Buffer
			b.WriteString("//! Generated ABI declarations for the corresponding Go source file.\nuse super::{c_char, c_void, Handle};\n\nunsafe extern \"C\" {\n")
			for _, v := range fs.Vars {
				b.WriteString(fmt.Sprintf("    pub fn %s() -> %s;\n", v.CName, rustCType(v.CType)))
			}
			for _, f := range fs.Funcs {
				b.WriteString(fmt.Sprintf("    pub fn %s(%s) -> %s;\n", f.CName, rustParams(f), rustCType(funcReturn(f))))
			}
			b.WriteString("}\n\n")
			for _, v := range fs.Vars {
				b.WriteString(fmt.Sprintf("/// Rust façade for `%s`.\n", v.CName))
				b.WriteString(fmt.Sprintf("pub fn %s() -> %s { unsafe { %s() } }\n\n", rustName(v.CName), rustCType(v.CType), v.CName))
			}
			for _, f := range fs.Funcs {
				name := rustName(f.CName)
				ret := rustCType(funcReturn(f))
				b.WriteString(fmt.Sprintf("/// Rust façade for `%s`.\n", f.CName))
				if f.HasError {
					call := rustFacadeArgs(f)
					if call != "" {
						call += ", "
					}
					call += "&mut error"
					b.WriteString(fmt.Sprintf("pub fn %s(%s) -> crate::Result<%s> { let mut error = 0u64; let value = unsafe { %s(%s) }; crate::support::result_value(value, error) }\n\n", name, rustFacadeParams(f), ret, f.CName, call))
				} else {
					b.WriteString(fmt.Sprintf("pub fn %s(%s) -> %s { unsafe { %s(%s) } }\n\n", name, rustParams(f), ret, f.CName, rustCallArgs(f)))
				}
			}
			content := strings.TrimRight(b.String(), "\n") + "\n"
			if err := os.WriteFile(filepath.Join(cd, "src", mod+".rs"), []byte(content), 0o644); err != nil {
				return err
			}
		}
	}
	return writeRustWorkspace(rd, crates)
}

func rustInterop(pkg string) string {
	if pkg == "sourceresolver" {
		return `//! Rust declarations for generated sourceresolver byte interop.
use std::ffi::c_void;

unsafe extern "C" {
    pub fn llb_sourceresolver_bytes_data(handle: u64, out_len: *mut i64) -> *const c_void;
}
`
	}
	return `//! Rust declarations for generated llb interop helpers.
use std::ffi::c_void;

unsafe extern "C" {
    pub fn llb_Definition_Bytes(def: u64, out_len: *mut i64, out_err: *mut u64) -> *mut c_void;
    pub fn llb_slice_string_new(items: *const *const std::ffi::c_char, len: i64) -> u64;
    pub fn llb_slice_state_new(items: *const u64, len: i64, out_err: *mut u64) -> u64;
    pub fn llb_PassthroughInputs_New(states: *const u64, outputs: *const bool, len: i64, out_err: *mut u64) -> u64;
    pub fn llb_slice_len(handle: u64) -> i64;
    pub fn llb_slice_string_at(handle: u64, index: i64) -> *mut std::ffi::c_char;
}
`
}

func rustName(c string) string {
	parts := strings.Split(c, "_")
	if len(parts) > 1 {
		parts = parts[1:]
	}
	var out []string
	for _, p := range parts {
		if p == "" {
			continue
		}
		var b strings.Builder
		for i, r := range p {
			if i > 0 && r >= 'A' && r <= 'Z' {
				b.WriteByte('_')
			}
			b.WriteRune(r)
		}
		out = append(out, strings.ToLower(b.String()))
	}
	name := strings.Join(out, "_")
	if name == "" {
		name = "call"
	}
	return rustIdent(name)
}

func rustCallArgs(f FuncSpec) string {
	var a []string
	if f.IsMethod {
		a = append(a, "self_")
	}
	for _, p := range f.Params {
		a = append(a, rustIdent(p.Name))
		if p.Kind == "variadic_handle" || p.Kind == "bytes" {
			a = append(a, p.Name+"Len")
		}
	}
	for i := 1; i < len(f.NonErrRets); i++ {
		a = append(a, fmt.Sprintf("out%d", i))
	}
	if f.HasError {
		a = append(a, "outErr")
	}
	return strings.Join(a, ", ")
}

func rustFacadeParams(f FuncSpec) string {
	params := rustParams(f)
	parts := strings.Split(params, ", ")
	if len(parts) > 0 && f.HasError {
		parts = parts[:len(parts)-1]
	}
	return strings.Join(parts, ", ")
}

func rustFacadeArgs(f FuncSpec) string {
	args := rustCallArgs(f)
	parts := strings.Split(args, ", ")
	if len(parts) > 0 && f.HasError {
		parts = parts[:len(parts)-1]
	}
	return strings.Join(parts, ", ")
}

func funcReturn(f FuncSpec) string {
	if len(f.NonErrRets) == 0 {
		return "C.uint64_t"
	}
	return f.NonErrRets[0].CType
}
func rustCType(s string) string {
	s = strings.TrimSpace(s)
	switch s {
	case "C.uint64_t":
		return "u64"
	case "C.int64_t":
		return "i64"
	case "C.int32_t":
		return "i32"
	case "C.double":
		return "f64"
	case "C.float":
		return "f32"
	case "C.bool":
		return "bool"
	case "*C.char":
		return "*mut c_char"
	case "unsafe.Pointer":
		return "*mut c_void"
	case "":
		return "()"
	}
	if strings.HasPrefix(s, "*C.") {
		return "*mut c_void"
	}
	return "u64"
}
func rustParams(f FuncSpec) string {
	var p []string
	if f.IsMethod {
		p = append(p, "self_: u64")
	}
	for _, x := range f.Params {
		name := rustIdent(x.Name)
		if x.Kind == "variadic_handle" {
			p = append(p, fmt.Sprintf("%s: *const u64, %sLen: i64", name, x.Name))
			continue
		}
		if x.Kind == "bytes" {
			p = append(p, fmt.Sprintf("%s: *const c_void, %sLen: i64", name, x.Name))
			continue
		}
		p = append(p, fmt.Sprintf("%s: %s", name, rustCType(x.CType)))
	}
	for i := 1; i < len(f.NonErrRets); i++ {
		p = append(p, fmt.Sprintf("out%d: *mut %s", i, rustCType(f.NonErrRets[i].CType)))
	}
	if f.HasError {
		p = append(p, "outErr: *mut u64")
	}
	return strings.Join(p, ", ")
}

func rustIdent(s string) string {
	switch s {
	case "ref", "fn", "type", "match", "override", "self", "Self", "crate", "mod", "move", "async", "await", "loop", "const", "static", "where", "in", "let", "use", "pub", "struct", "enum", "trait", "impl", "dyn", "return", "true", "false":
		return "r#" + s
	}
	return s
}
func writeRustWorkspace(rd string, crates []string) error {
	sort.Strings(crates)
	var b bytes.Buffer
	b.WriteString("[workspace]\nresolver = \"2\"\nmembers = [\n")
	for _, c := range crates {
		b.WriteString(fmt.Sprintf("    \"%s\",\n", c))
	}
	b.WriteString("]\n")
	return os.WriteFile(filepath.Join(rd, "Cargo.toml"), b.Bytes(), 0o644)
}
