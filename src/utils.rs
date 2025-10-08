use std::ffi::CString;

use crate::error::Error;

pub fn to_cstring(str: String) -> Result<CString, Error> {
    Ok(CString::new(str).map_err(|e| format!("CString: {:?}", e))?)
}
