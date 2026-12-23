//! Kestrel WebAssembly ABI v2 SDK.
//!
//! Provides self-describing manifests, typed JSON requests & responses, dynamic dashboard config
//! fields, guild-scoped KV storage, allowlisted HTTPS fetches, and structured host logging.
pub use serde;
use serde::{Deserialize, Serialize};
pub use serde_json;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Request {
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub guild: String,
    #[serde(default)]
    pub channel: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub now: u64,
    #[serde(default)]
    pub config: BTreeMap<String, Value>,
}

impl Request {
    pub fn config_str(&self, key: &str) -> Option<&str> {
        self.config.get(key)?.as_str()
    }

    pub fn config_u64(&self, key: &str) -> Option<u64> {
        let v = self.config.get(key)?;
        v.as_u64().or_else(|| v.as_str()?.parse().ok())
    }

    pub fn config_bool(&self, key: &str) -> Option<bool> {
        self.config.get(key)?.as_bool()
    }
}

#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
pub struct Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub announcements: Vec<Announcement>,
}

impl Response {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn reply(text: impl Into<String>) -> Self {
        Self {
            reply: Some(text.into()),
            ..Self::default()
        }
    }

    pub fn refresh(text: impl Into<String>) -> Self {
        Self {
            refresh: Some(text.into()),
            ..Self::default()
        }
    }

    pub fn announce(announcements: Vec<Announcement>) -> Self {
        Self {
            announcements,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Announcement {
    pub channel: String,
    pub key: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default)]
    pub cooldown_minutes: u16,
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "kestrel")]
unsafe extern "C" {
    fn kv_get(key_ptr: u32, key_len: u32, out_ptr: u32, out_cap: u32) -> i32;
    fn kv_set(key_ptr: u32, key_len: u32, val_ptr: u32, val_len: u32) -> i32;
    fn kv_del(key_ptr: u32, key_len: u32) -> i32;
    fn http_get(url_ptr: u32, url_len: u32, out_ptr: u32, out_cap: u32) -> i32;
    fn log(level: u32, msg_ptr: u32, msg_len: u32);
}

#[cfg(not(target_arch = "wasm32"))]
std::thread_local! {
    static TEST_KV: std::cell::RefCell<BTreeMap<String, String>> = const { std::cell::RefCell::new(BTreeMap::new()) };
}

#[cfg(not(target_arch = "wasm32"))]
pub fn reset_test_kv() {
    TEST_KV.with(|m| m.borrow_mut().clear());
}

pub fn kv_get_str(key: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = vec![0u8; 4096];
        let rc = unsafe {
            kv_get(
                key.as_ptr() as u32,
                key.len() as u32,
                buf.as_mut_ptr() as u32,
                buf.len() as u32,
            )
        };
        if rc < 0 {
            return None;
        }
        buf.truncate(rc as usize);
        String::from_utf8(buf).ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        TEST_KV.with(|m| m.borrow().get(key).cloned())
    }
}

pub fn kv_set_str(key: &str, value: &str) -> Result<(), i32> {
    #[cfg(target_arch = "wasm32")]
    {
        let rc = unsafe {
            kv_set(
                key.as_ptr() as u32,
                key.len() as u32,
                value.as_ptr() as u32,
                value.len() as u32,
            )
        };
        if rc == 0 { Ok(()) } else { Err(rc) }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        TEST_KV.with(|m| {
            let mut map = m.borrow_mut();
            if !map.contains_key(key) && map.len() >= 64 {
                return Err(-4);
            }
            map.insert(key.to_owned(), value.to_owned());
            Ok(())
        })
    }
}

pub fn kv_delete(key: &str) -> Result<(), i32> {
    #[cfg(target_arch = "wasm32")]
    {
        let rc = unsafe { kv_del(key.as_ptr() as u32, key.len() as u32) };
        if rc == 0 { Ok(()) } else { Err(rc) }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        TEST_KV.with(|m| {
            m.borrow_mut().remove(key);
        });
        Ok(())
    }
}

pub fn http_get_bytes(url: &str) -> Result<Vec<u8>, i32> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = vec![0u8; 64 * 1024];
        let rc = unsafe {
            http_get(
                url.as_ptr() as u32,
                url.len() as u32,
                buf.as_mut_ptr() as u32,
                buf.len() as u32,
            )
        };
        if rc < 0 {
            return Err(rc);
        }
        buf.truncate(rc as usize);
        Ok(buf)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = url;
        Err(-2)
    }
}

pub fn log_msg(level: u32, msg: &str) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        log(level, msg.as_ptr() as u32, msg.len() as u32);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (level, msg);
    }
}

#[macro_export]
macro_rules! export {
    ($manifest:expr, $handler:path) => {
        #[doc(hidden)]
        pub const __KESTREL_MANIFEST: &str = $manifest;
        #[cfg(target_arch = "wasm32")]
        mod abi_v2 {
            static mut INPUT: [u8; 65536] = [0; 65536];
            static mut OUTPUT: [u8; 16384] = [0; 16384];

            #[unsafe(no_mangle)]
            pub extern "C" fn kestrel_manifest() -> u64 {
                ((super::__KESTREL_MANIFEST.as_ptr() as u64) << 32)
                    | super::__KESTREL_MANIFEST.len() as u64
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn kestrel_input() -> u32 {
                (&raw mut INPUT) as u32
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn kestrel_v2(size: u32) -> u64 {
                if size as usize > 65536 {
                    return 0;
                }
                // SAFETY: single-threaded Wasm guest; host finished writing INPUT before call.
                let bytes = unsafe {
                    core::slice::from_raw_parts((&raw const INPUT).cast::<u8>(), size as usize)
                };
                let Ok(req) = $crate::serde_json::from_slice::<$crate::Request>(bytes) else {
                    return 0;
                };
                let response: $crate::Response = $handler(&req);
                let Ok(encoded) = $crate::serde_json::to_vec(&response) else {
                    return 0;
                };
                if encoded.len() > 16384 {
                    return 0;
                }
                // SAFETY: single-threaded guest; OUTPUT stays valid after returning to host.
                unsafe {
                    (&raw mut OUTPUT)
                        .cast::<u8>()
                        .copy_from_nonoverlapping(encoded.as_ptr(), encoded.len());
                    (((&raw const OUTPUT) as u64) << 32) | encoded.len() as u64
                }
            }
        }
    };
}
