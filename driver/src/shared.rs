//! The page of memory that the driver writes and apps read: `PadShared` in client/ihupad.h.
use crate::gip::State;
use core::mem::offset_of;
use core::ptr::{addr_of, addr_of_mut};
use core::sync::atomic::{fence, Ordering::SeqCst};

pub const MAGIC: u32 = 0x3244_4150; // "PAD2"
pub const SIZE: u32 = 4096;

#[repr(C)]
pub struct Shared {
    magic: u32,
    seq: u32,
    attached: u32,
    packets: u32,
    errors: u32,
    last_error: u32,
    state: State,
}
const _: () = assert!(offset_of!(Shared, state) == 24 && size_of::<Shared>() == 40);

/// The driver's hold on the page. Apps can write it too, so nothing read from it is ever trusted: what counts is kept here.
#[derive(Clone, Copy)]
pub struct Page {
    at: *mut Shared,
    seq: u32,
    packets: u32,
    errors: u32,
}

impl Page {
    /// # Safety
    /// `at` is null or a mapping of SIZE bytes that stays until the last use of this Page.
    pub unsafe fn new(at: *mut Shared) -> Option<Page> {
        if at.is_null() {
            return None;
        }
        // go on from the count that is there, so an app that is reading notices
        let seq = addr_of!((*at).seq).read_volatile() & !1;
        Some(Page { at, seq, packets: 0, errors: 0 })
    }
    pub fn write(&mut self, attached: bool, state: &State) {
        self.seq = self.seq.wrapping_add(2);
        // SAFETY: new()'s promise; the driver has one writer at a time
        unsafe {
            addr_of_mut!((*self.at).seq).write_volatile(self.seq.wrapping_sub(1));
            fence(SeqCst);
            addr_of_mut!((*self.at).magic).write_volatile(MAGIC);
            addr_of_mut!((*self.at).attached).write_volatile(attached as u32);
            addr_of_mut!((*self.at).packets).write_volatile(self.packets);
            addr_of_mut!((*self.at).state).write_volatile(*state);
            fence(SeqCst);
            addr_of_mut!((*self.at).seq).write_volatile(self.seq);
        }
    }
    pub fn packet(&mut self) {
        self.packets = self.packets.wrapping_add(1);
    }
    pub fn error(&mut self, code: u32) {
        self.errors = self.errors.wrapping_add(1);
        // SAFETY: as in write()
        unsafe {
            addr_of_mut!((*self.at).errors).write_volatile(self.errors);
            addr_of_mut!((*self.at).last_error).write_volatile(code);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_sees_whole_states_only() {
        let mut m: Shared = unsafe { core::mem::zeroed() };
        m.seq = 7; // a driver that ended in the middle
        let mut p = unsafe { Page::new(&mut m) }.unwrap();
        p.packet();
        p.write(true, &State { buttons: 0x10, lx: -5, ..State::default() });
        assert_eq!((m.magic, m.seq, m.attached, m.packets, m.state.buttons, m.state.lx), (MAGIC, 8, 1, 1, 0x10, -5));
        p.write(false, &State::default());
        assert_eq!((m.seq, m.attached, m.state), (10, 0, State::default()));
        assert!(unsafe { Page::new(core::ptr::null_mut()) }.is_none());
    }
}
