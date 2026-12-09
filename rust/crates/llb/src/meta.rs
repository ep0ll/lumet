//! meta.go: state options (env, dir, user, ...) and `EnvList`.
use sys::meta as m;

use crate::exec::{NetMode, SecurityMode};
use crate::state::{State, StateOption};
use crate::support::*;

handle_types!(EnvList);

str2_opt!(add_env, StateOption, m::llb_AddEnv);
str_opt!(del_env, StateOption, m::llb_DelEnv);
str_opt!(dir, StateOption, m::llb_Dir);
str_opt!(user, StateOption, m::llb_User);
str_opt!(hostname, StateOption, m::llb_Hostname);
pub fn network(n: NetMode) -> Result<StateOption> {
    StateOption::wrap(unsafe { m::llb_Network(n.raw()) })
}
pub fn security(s: SecurityMode) -> Result<StateOption> {
    StateOption::wrap(unsafe { m::llb_Security(s.raw()) })
}
pub fn reset(other: &State) -> Result<StateOption> {
    StateOption::wrap(unsafe { m::llb_Reset(other.id()) })
}

impl EnvList {
    pub fn get(&self, k: &str) -> Result<Option<String>> {
        let k = c(k)?;
        let mut found = false;
        let v = unsafe { m::llb_EnvList_Get(self.id(), cp(&k), &mut found) };
        let v = unsafe { take_string(v) };
        Ok(if found { v } else { None })
    }
    pub fn keys(&self) -> Vec<String> {
        read_string_slice(unsafe { m::llb_EnvList_Keys(self.id()) })
    }
    pub fn to_array(&self) -> Vec<String> {
        read_string_slice(unsafe { m::llb_EnvList_ToArray(self.id()) })
    }
    pub fn add_or_replace(&self, k: &str, v: &str) -> Result<EnvList> {
        let (k, v) = (c(k)?, c(v)?);
        EnvList::wrap(unsafe { m::llb_EnvList_AddOrReplace(self.id(), cp(&k), cp(&v)) })
    }
    pub fn set_default(&self, k: &str, v: &str) -> Result<EnvList> {
        let (k, v) = (c(k)?, c(v)?);
        EnvList::wrap(unsafe { m::llb_EnvList_SetDefault(self.id(), cp(&k), cp(&v)) })
    }
    pub fn delete(&self, k: &str) -> Result<EnvList> {
        let k = c(k)?;
        EnvList::wrap(unsafe { m::llb_EnvList_Delete(self.id(), cp(&k)) })
    }
}
