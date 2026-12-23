use std::ffi::c_void;
use std::path::Path;

use windows::core::{w, Interface, GUID, HRESULT, HSTRING, IUnknown};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, IServiceProvider, CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};

const IMMERSIVE_SHELL: GUID = GUID::from_u128(0xC2F03A33_21F5_47FA_B4BB_156362A2F239);
const DESKTOP_MANAGER: GUID = GUID::from_u128(0xC5E0CDCA_7B6E_41B2_9FC4_D93975CC467B);
const IID_DESKTOP_MANAGER: GUID = GUID::from_u128(0x53F5CA0B_158F_4124_900C_057158060B27);

/// The interface is undocumented: older builds share its IID but order the methods differently.
const FIRST_KNOWN_BUILD: u32 = 26100;
const UPDATE_WALLPAPER_FOR_ALL_DESKTOPS: usize = 18;

fn windows_build() -> Option<u32> {
    let mut text = [0u16; 16];
    let mut bytes = std::mem::size_of_val(&text) as u32;
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuild"),
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
        .ok()
        .ok()?;
    }
    let len = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..len]).parse().ok()
}

/// Windows keeps one wallpaper per virtual desktop and the public API only changes the visible one.
pub fn apply_to_all(path: &Path) -> Result<(), String> {
    let build = windows_build().ok_or("unknown Windows build")?;
    if build < FIRST_KNOWN_BUILD {
        return Err(format!("not supported on Windows build {build}"));
    }
    let path = HSTRING::from(path.as_os_str());
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let shell: IServiceProvider = CoCreateInstance(&IMMERSIVE_SHELL, None, CLSCTX_LOCAL_SERVER)
            .map_err(|e| format!("ImmersiveShell: {e}"))?;
        let mut raw: *mut c_void = std::ptr::null_mut();
        (Interface::vtable(&shell).QueryService)(
            shell.as_raw(),
            &DESKTOP_MANAGER,
            &IID_DESKTOP_MANAGER,
            &mut raw,
        )
        .ok()
        .map_err(|e| format!("desktop manager: {e}"))?;
        let manager = IUnknown::from_raw(raw);

        type Update = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
        let methods = *(manager.as_raw() as *const *const *const c_void);
        let update: Update = std::mem::transmute(*methods.add(UPDATE_WALLPAPER_FOR_ALL_DESKTOPS));
        update(manager.as_raw(), std::mem::transmute_copy(&path))
            .ok()
            .map_err(|e| format!("update all desktops: {e}"))
    }
}
