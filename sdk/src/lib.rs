//! ABI 1. One instance per invocation. No WASI, imports or shared memory.
#![no_std]
#[macro_export]
macro_rules! export {
    ($handler:path) => {
        #[cfg(target_arch = "wasm32")]
        mod abi {
            static mut INPUT: [u8; 1024] = [0; 1024];

            #[unsafe(no_mangle)]
            pub extern "C" fn kestrel_input() -> u32 {
                (&raw mut INPUT) as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn kestrel_v1(size: u32, seed: u32) -> u64 {
                if size > 1024 {
                    return 0;
                }
                // SAFETY: the host stops writing before calling this single-threaded
                // guest. No imports or callbacks can mutate INPUT during the call.
                let bytes = unsafe {
                    core::slice::from_raw_parts((&raw const INPUT).cast::<u8>(), size as usize)
                };
                let Ok(text) = core::str::from_utf8(bytes) else {
                    return 0;
                };
                let output: &str = $handler(text, seed);
                ((output.as_ptr() as u64) << 32) | output.len() as u64
            }
            #[panic_handler]
            fn trap(_: &core::panic::PanicInfo) -> ! {
                core::arch::wasm32::unreachable()
            }
        }
    };
}
