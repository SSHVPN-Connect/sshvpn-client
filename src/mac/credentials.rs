use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use std::io;
#[cfg(not(test))]
use std::{ffi::c_void, ptr};

#[cfg(not(test))]
#[link(name = "Security", kind = "framework")]
extern "C" {
    fn SecKeychainFindGenericPassword(
        list: *const c_void,
        sl: u32,
        service: *const u8,
        al: u32,
        account: *const u8,
        len: *mut u32,
        data: *mut *mut u8,
        item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainAddGenericPassword(
        list: *const c_void,
        sl: u32,
        service: *const u8,
        al: u32,
        account: *const u8,
        len: u32,
        data: *const u8,
        item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainItemFreeContent(attr: *mut c_void, data: *mut u8) -> i32;
}
fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(b)
}
// Unit tests must never read or create the user's Keychain entry.
#[cfg(test)]
fn cipher(_: bool) -> io::Result<Aes256Gcm> {
    static KEY: std::sync::LazyLock<[u8; 32]> =
        std::sync::LazyLock::new(|| random().expect("test key"));
    Ok(Aes256Gcm::new((&*KEY).into()))
}

#[cfg(not(test))]
fn cipher(create: bool) -> io::Result<Aes256Gcm> {
    let service = b"SSHVPN-Connect.SSH-Tunnel";
    let account = b"profile-key-v1";
    let mut data = ptr::null_mut();
    let mut size = 0;
    let status = unsafe {
        SecKeychainFindGenericPassword(
            ptr::null(),
            service.len() as _,
            service.as_ptr(),
            account.len() as _,
            account.as_ptr(),
            &mut size,
            &mut data,
            ptr::null_mut(),
        )
    };
    if status == 0 && !data.is_null() {
        let key =
            unsafe { Aes256Gcm::new_from_slice(std::slice::from_raw_parts(data, size as usize)) };
        unsafe {
            SecKeychainItemFreeContent(ptr::null_mut(), data);
        }
        return key.map_err(|_| io::Error::other("Invalid Keychain key"));
    }
    if status == -25300 && create {
        let key = random::<32>()?;
        let result = unsafe {
            SecKeychainAddGenericPassword(
                ptr::null(),
                service.len() as _,
                service.as_ptr(),
                account.len() as _,
                account.as_ptr(),
                32,
                key.as_ptr(),
                ptr::null_mut(),
            )
        };
        if result == 0 {
            return Ok(Aes256Gcm::new((&key).into()));
        }
        if result == -25299 {
            return cipher(false);
        }
        return Err(io::Error::other(format!("Keychain {result}")));
    }
    Err(io::Error::other(format!("Keychain {status}")))
}
pub fn encrypt(secret: &str) -> io::Result<Vec<u8>> {
    let nonce = random::<12>()?;
    let mut out = nonce.to_vec();
    out.extend(
        cipher(true)?
            .encrypt(Nonce::from_slice(&nonce), secret.as_bytes())
            .map_err(|_| io::Error::other("Encryption failed"))?,
    );
    Ok(out)
}
pub fn decrypt(data: &[u8]) -> io::Result<String> {
    if data.len() < 28 {
        return Err(io::Error::other("Invalid credential"));
    }
    let plain = cipher(false)?
        .decrypt(Nonce::from_slice(&data[..12]), &data[12..])
        .map_err(|_| io::Error::other("Invalid credential"))?;
    String::from_utf8(plain).map_err(io::Error::other)
}
