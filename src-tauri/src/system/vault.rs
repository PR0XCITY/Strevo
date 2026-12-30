use windows::core::{Result, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};

pub fn write_secret(name: &str, b: &[u8]) -> Result<()> {
    let mut n: Vec<u16> = name.encode_utf16().collect();
    n.push(0);
    let mut b = b.to_vec();
    let c = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(n.as_mut_ptr()),
        CredentialBlobSize: b.len() as u32,
        CredentialBlob: b.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    unsafe { CredWriteW(&c, 0) }
}

pub fn read_secret(name: &str) -> Result<Option<Vec<u8>>> {
    let n = HSTRING::from(name);
    let mut p: *mut CREDENTIALW = std::ptr::null_mut();
    match unsafe { CredReadW(PCWSTR(n.as_ptr()), CRED_TYPE_GENERIC, None, &mut p) } {
        Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => return Ok(None),
        r => r?,
    }
    let b = unsafe {
        let c = &*p;
        let l = match c.CredentialBlobSize {
            0 => Vec::new(),
            z => std::slice::from_raw_parts(c.CredentialBlob, z as usize).to_vec(),
        };
        CredFree(p.cast());
        l
    };
    Ok(Some(b))
}

pub fn delete_secret(name: &str) -> Result<()> {
    let n = HSTRING::from(name);
    match unsafe { CredDeleteW(PCWSTR(n.as_ptr()), CRED_TYPE_GENERIC, None) } {
        Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => Ok(()),
        r => r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_is_kept_and_removed() {
        let n = format!("Strevo test {}", std::process::id());
        assert_eq!(read_secret(&n).unwrap(), None);
        write_secret(&n, &[7; 32]).unwrap();
        assert_eq!(read_secret(&n).unwrap(), Some(vec![7; 32]));
        delete_secret(&n).unwrap();
        assert_eq!(read_secret(&n).unwrap(), None);
        delete_secret(&n).unwrap();
    }
}
