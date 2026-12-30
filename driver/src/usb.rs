//! The unit's calls: coredll (imports by the SDK's names, ihu_x_NAME) and usbd.dll's table. The offsets were read in the unit's own usbd.dll
//! and in the two drivers of the unit that use them, usbmsc.dll and usbehid.dll.
use core::ffi::c_void;
use core::mem::offset_of;

pub type Handle = *mut c_void;
pub type Usb = *mut c_void;
pub type Done = unsafe extern "C" fn(*mut c_void) -> u32;
pub type Notify = unsafe extern "C" fn(*mut c_void, u32, *mut u32, *mut u32) -> i32;

extern "C" {
    #[link_name = "ihu_x_CreateEventW"]
    pub fn create_event(sa: *const c_void, manual: i32, set: i32, name: *const u16) -> Handle;
    #[link_name = "ihu_x_EventModify"]
    pub fn event_modify(event: Handle, what: u32) -> i32;
    #[link_name = "ihu_x_CloseHandle"]
    pub fn close_handle(h: Handle) -> i32;
    #[link_name = "ihu_x_WaitForSingleObject"]
    pub fn wait(h: Handle, ms: u32) -> u32;
    #[link_name = "ihu_x_WaitForMultipleObjects"]
    pub fn wait_any(n: u32, h: *const Handle, all: i32, ms: u32) -> u32;
    #[link_name = "ihu_x_CreateThread"]
    pub fn create_thread(sa: *const c_void, stack: u32, start: Done, arg: *mut c_void, flags: u32, id: *mut u32) -> Handle;
    #[link_name = "ihu_x_CreateFileMappingW"]
    pub fn create_mapping(file: Handle, sa: *const c_void, protect: u32, high: u32, low: u32, name: *const u16) -> Handle;
    #[link_name = "ihu_x_MapViewOfFile"]
    pub fn map_view(map: Handle, access: u32, high: u32, low: u32, n: u32) -> *mut c_void;
    #[link_name = "ihu_x_UnmapViewOfFile"]
    pub fn unmap_view(at: *const c_void) -> i32;
    #[link_name = "ihu_x_GetLastError"]
    pub fn last_error() -> u32;
    #[link_name = "ihu_x_NKDbgPrintfW"]
    pub fn debug(format: *const u16, ...);
}
pub const EVENT_RESET: u32 = 2;
pub const EVENT_SET: u32 = 3;
pub const FOR_EVER: u32 = !0;

/// Text for the unit: UTF-16 with a 0 at the end.
pub const fn wide<const N: usize>(s: &str) -> [u16; N] {
    let (s, mut w, mut i) = (s.as_bytes(), [0; N], 0);
    while i < s.len() {
        w[i] = s[i] as u16;
        i += 1;
    }
    w
}
#[allow(unused_macros)]
macro_rules! w {
    ($s:expr) => {{
        static W: [u16; $s.len() + 1] = crate::usb::wide($s);
        W.as_ptr()
    }};
}
#[allow(unused_macros)]
/// A line in the unit's debug log. printf's %d, %x and %s; whole numbers and pointers only.
macro_rules! say {
    ($s:expr $(, $a:expr)*) => {
        // SAFETY: the texts below have as many % as arguments
        #[allow(unused_unsafe)]
        unsafe { crate::usb::debug(w!(concat!("[gamepad] ", $s, "\r\n")) $(, $a)*) }
    };
}
#[allow(unused_imports)]
pub(crate) use {say, w};

/// USB_FUNCS of CE: what usbd.dll gives a driver.
#[repr(C)]
pub struct Funcs {
    pub size: u32,
    _a: [usize; 2],
    pub register_notification: unsafe extern "C" fn(Usb, Notify, *mut c_void) -> i32, // 0c
    _b: [usize; 9],
    pub device_info: unsafe extern "C" fn(Usb) -> *const u8, // 34
    _c: [usize; 9],
    pub open_pipe: unsafe extern "C" fn(Usb, *const u8) -> Usb, // 5c
    _d: usize,
    pub reset_pipe: unsafe extern "C" fn(Usb) -> i32, // 64
    pub close_pipe: unsafe extern "C" fn(Usb) -> i32, // 68
    _e: [usize; 3],
    pub interrupt: unsafe extern "C" fn(Usb, Done, *mut c_void, u32, u32, *mut c_void, u32) -> Usb, // 78
    _f: [usize; 2],
    pub status: unsafe extern "C" fn(Usb, *mut u32, *mut u32) -> i32, // 84
    _g: usize,
    pub abort: unsafe extern "C" fn(Usb, u32) -> i32, // 8c
    pub close: unsafe extern "C" fn(Usb) -> i32,      // 90
}
pub const NEEDED: u32 = 0x94;
#[cfg(target_pointer_width = "32")]
const _: () = assert!(
    offset_of!(Funcs, register_notification) == 0x0c && offset_of!(Funcs, device_info) == 0x34 && offset_of!(Funcs, open_pipe) == 0x5c
        && offset_of!(Funcs, close_pipe) == 0x68 && offset_of!(Funcs, interrupt) == 0x78 && offset_of!(Funcs, status) == 0x84
        && offset_of!(Funcs, close) == 0x90 && size_of::<Funcs>() == NEEDED as usize
);

unsafe fn pointer(at: *const u8) -> Option<*const u8> {
    let p = (at as *const *const u8).read();
    (!p.is_null()).then_some(p)
}

/// The in and the out endpoint of the pad's first interface, of a device's description from `device_info`.
///
/// # Safety
/// `device` is what usbd.dll gave for a device that is there.
pub unsafe fn endpoints(device: *const u8) -> Option<(*const u8, *const u8)> {
    let config = pointer(device.add(0x1c))?;
    let count = (config.add(0x14) as *const u32).read().min(32) as usize;
    let first = pointer(config.add(0x18))?;
    for i in (0..count).map(|k| first.add(k * 0x1c)) {
        let field = |n: usize| i.add(n).read();
        if (field(6), field(7)) != (0, 0) || (field(9), field(10), field(11)) != (255, 71, 208) {
            continue;
        }
        let list = pointer(i.add(0x14))?;
        let (mut input, mut output) = (None, None);
        for e in (0..field(8).min(16) as usize).map(|k| list.add(k * 0x14 + 4)) {
            if e.add(3).read() & 3 == 3 {
                // an interrupt endpoint
                *if e.add(2).read() & 0x80 != 0 { &mut input } else { &mut output } = Some(e);
            }
        }
        return Some((input?, output?));
    }
    None
}
