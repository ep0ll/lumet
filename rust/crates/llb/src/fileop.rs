//! fileop.go: `FileOp` and file actions (mkdir, mkfile, symlink, rm, copy).
use sys::fileop as f;

use crate::state::{Constraints, State};
use crate::support::*;

handle_types!(
    FileOp,
    FileAction,
    MkdirOption,
    MkfileOption,
    SymlinkOption,
    RmOption,
    CopyOption,
    ChownOption
);
convert!(ChownOption => MkdirOption, MkfileOption, SymlinkOption, CopyOption);

/// Go `os.FileMode`.
pub type FileMode = u64;

pub fn new_file_op(s: &State, action: &FileAction, c_: &Constraints) -> Result<FileOp> {
    FileOp::wrap(unsafe { f::llb_NewFileOp(s.id(), action.id(), c_.id()) })
}
vertex_impl!(
    FileOp,
    f::llb_FileOp_Output,
    f::llb_FileOp_Inputs,
    f::llb_FileOp_Validate,
    f::llb_FileOp_Marshal
);

pub fn mkdir(p: &str, m: FileMode, opts: &[MkdirOption]) -> Result<FileAction> {
    let s = c(p)?;
    let o = ids(opts);
    let (pp, n) = sl(&o);
    FileAction::wrap(unsafe { f::llb_Mkdir(cp(&s), m, pp, n) })
}
pub fn mkfile(p: &str, m: FileMode, data: &[u8], opts: &[MkfileOption]) -> Result<FileAction> {
    let s = c(p)?;
    let o = ids(opts);
    let (pp, n) = sl(&o);
    FileAction::wrap(unsafe {
        f::llb_Mkfile(cp(&s), m, data.as_ptr().cast(), data.len() as i64, pp, n)
    })
}
pub fn symlink(old: &str, new: &str, opts: &[SymlinkOption]) -> Result<FileAction> {
    let (a, b) = (c(old)?, c(new)?);
    let o = ids(opts);
    let (p, n) = sl(&o);
    FileAction::wrap(unsafe { f::llb_Symlink(cp(&a), cp(&b), p, n) })
}
pub fn rm(path: &str, opts: &[RmOption]) -> Result<FileAction> {
    let s = c(path)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    FileAction::wrap(unsafe { f::llb_Rm(cp(&s), p, n) })
}
pub fn copy(input: &State, src: &str, dest: &str, opts: &[CopyOption]) -> Result<FileAction> {
    let (a, b) = (c(src)?, c(dest)?);
    let o = ids(opts);
    let (p, n) = sl(&o);
    FileAction::wrap(unsafe { f::llb_Copy(input.id(), cp(&a), cp(&b), p, n) })
}

impl FileAction {
    pub fn mkdir(&self, p: &str, m: FileMode, opts: &[MkdirOption]) -> Result<FileAction> {
        let s = c(p)?;
        let o = ids(opts);
        let (pp, n) = sl(&o);
        FileAction::wrap(unsafe { f::llb_FileAction_Mkdir(self.id(), cp(&s), m, pp, n) })
    }
    pub fn mkfile(
        &self,
        p: &str,
        m: FileMode,
        data: &[u8],
        opts: &[MkfileOption],
    ) -> Result<FileAction> {
        let s = c(p)?;
        let o = ids(opts);
        let (pp, n) = sl(&o);
        FileAction::wrap(unsafe {
            f::llb_FileAction_Mkfile(
                self.id(),
                cp(&s),
                m,
                data.as_ptr().cast(),
                data.len() as i64,
                pp,
                n,
            )
        })
    }
    pub fn symlink(&self, old: &str, new: &str, opts: &[SymlinkOption]) -> Result<FileAction> {
        let (a, b) = (c(old)?, c(new)?);
        let o = ids(opts);
        let (p, n) = sl(&o);
        FileAction::wrap(unsafe { f::llb_FileAction_Symlink(self.id(), cp(&a), cp(&b), p, n) })
    }
    pub fn rm(&self, p: &str, opts: &[RmOption]) -> Result<FileAction> {
        let s = c(p)?;
        let o = ids(opts);
        let (pp, n) = sl(&o);
        FileAction::wrap(unsafe { f::llb_FileAction_Rm(self.id(), cp(&s), pp, n) })
    }
    pub fn copy(
        &self,
        input: &State,
        src: &str,
        dest: &str,
        opts: &[CopyOption],
    ) -> Result<FileAction> {
        let (a, b) = (c(src)?, c(dest)?);
        let o = ids(opts);
        let (p, n) = sl(&o);
        FileAction::wrap(unsafe {
            f::llb_FileAction_Copy(self.id(), input.id(), cp(&a), cp(&b), p, n)
        })
    }
    /// `FileAction.WithState`: use another state as a copy input.
    pub fn with_state(&self, s: &State) -> Result<State> {
        State::wrap(unsafe { f::llb_FileAction_WithState(self.id(), s.id()) })
    }
}

bool_opt!(with_parents, MkdirOption, f::llb_WithParents);
bool_opt!(with_allow_not_found, RmOption, f::llb_WithAllowNotFound);
bool_opt!(with_allow_wildcard, RmOption, f::llb_WithAllowWildcard);
str_opt!(with_user, ChownOption, f::llb_WithUser);
pub fn with_uidgid(uid: i64, gid: i64) -> Result<ChownOption> {
    ChownOption::wrap(unsafe { f::llb_WithUIDGID(uid, gid) })
}
strs_opt!(
    with_exclude_patterns,
    CopyOption,
    f::llb_WithExcludePatterns
);
