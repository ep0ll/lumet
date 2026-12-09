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
		lib.WriteString("pub type AbiResult<T> = std::result::Result<T, Handle>;\n\n")
		lib.WriteString("mod support;\npub use support::{AbiError, AbiString, Result};\n\n")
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
					seen[f.RecvType] = true
				}
			}
		}
		if err := os.WriteFile(filepath.Join(cd, "src/lib.rs"), lib.Bytes(), 0o644); err != nil {
			return err
		}
		support := `//! Shared handwritten safety and ownership helpers for generated bindings.
use std::ffi::{c_char, CStr, CString, NulError};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AbiError { pub message: String }
impl AbiError { pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } } }
impl fmt::Display for AbiError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) } }
impl std::error::Error for AbiError {}
pub type Result<T> = std::result::Result<T, AbiError>;

pub struct AbiString { ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char) }
impl AbiString {
    pub unsafe fn from_raw(ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char)) -> Option<Self> { (!ptr.is_null()).then_some(Self { ptr, free }) }
    pub fn to_string_lossy(&self) -> String { unsafe { CStr::from_ptr(self.ptr).to_string_lossy().into_owned() } }
}
impl Drop for AbiString { fn drop(&mut self) { unsafe { (self.free)(self.ptr) } } }
pub fn cstring(value: &str) -> std::result::Result<CString, NulError> { CString::new(value) }
pub fn bytes_args(value: &[u8]) -> (*const std::ffi::c_void, i64) { (value.as_ptr().cast(), value.len() as i64) }
`
		if err := os.WriteFile(filepath.Join(cd, "src", "support.rs"), []byte(support), 0o644); err != nil {
			return err
		}
		cargo := fmt.Sprintf("[package]\nname = \"lumet-%s\"\nversion = \"0.1.0\"\nedition = \"2021\"\n", name)
		if name == "llb" {
			cargo += "\n[dependencies]\nprost = \"0.14\"\nsolver = { path = \"/Users/sai/vscode/llb-rs/crates/solver\" }\n"
		}
		if err := os.WriteFile(filepath.Join(cd, "Cargo.toml"), []byte(cargo), 0o644); err != nil {
			return err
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
			b.WriteString("}\n")
			if err := os.WriteFile(filepath.Join(cd, "src", mod+".rs"), b.Bytes(), 0o644); err != nil {
				return err
			}
		}
	}
	return writeRustWorkspace(rd, crates)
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
