use enigo::{Enigo, Keyboard, Settings};
use winapi::{
    shared::minwindef::{LPARAM, WPARAM},
    um::{
        libloaderapi::GetModuleHandleA,
        winuser::{
            CallNextHookEx, DispatchMessageA, GetAsyncKeyState, GetMessageA, KBDLLHOOKSTRUCT,
            SetWindowsHookExA, TranslateMessage, UnhookWindowsHookEx, VK_CONTROL, VK_LCONTROL,
            VK_LMENU, VK_LSHIFT, VK_MENU, VK_RCONTROL, VK_RETURN, VK_RMENU, VK_RSHIFT, VK_SHIFT,
            WH_KEYBOARD_LL, WM_KEYDOWN,
        },
    },
};

fn main() {
    unsafe {
        let instance = GetModuleHandleA(std::ptr::null());
        let hook = SetWindowsHookExA(WH_KEYBOARD_LL, Some(hook_proc), instance, 0);

        let mut msg = std::mem::zeroed();
        while GetMessageA(&raw mut msg, std::ptr::null_mut(), 0, 0) != 0 {
            TranslateMessage(&raw const msg);
            DispatchMessageA(&raw const msg);
        }
        UnhookWindowsHookEx(hook);
    }
}

unsafe extern "system" fn hook_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> isize {
    let ks = unsafe { &*(l_param as *const KBDLLHOOKSTRUCT) };
    if w_param == WM_KEYDOWN as WPARAM && ks.vkCode == VK_RETURN as u32 {
        let down = (unsafe { GetAsyncKeyState(VK_CONTROL) } & 0x8000u16 as i16) != 0
            || (unsafe { GetAsyncKeyState(VK_LCONTROL) } & 0x8000u16 as i16) != 0
            || unsafe { GetAsyncKeyState(VK_RCONTROL) & 0x8000u16 as i16 } != 0
            || unsafe { GetAsyncKeyState(VK_SHIFT) & 0x8000u16 as i16 } != 0
            || unsafe { GetAsyncKeyState(VK_LSHIFT) & 0x8000u16 as i16 } != 0
            || unsafe { GetAsyncKeyState(VK_RSHIFT) & 0x8000u16 as i16 } != 0
            || unsafe { GetAsyncKeyState(VK_MENU) & 0x8000u16 as i16 } != 0
            || unsafe { GetAsyncKeyState(VK_LMENU) & 0x8000u16 as i16 } != 0
            || unsafe { GetAsyncKeyState(VK_RMENU) & 0x8000u16 as i16 } != 0;
        if !down {
            let mut enigo = Enigo::new(&Settings::default()).unwrap();
            enigo.text("desuwa").unwrap();
        }
    }

    unsafe { CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param) }
}
