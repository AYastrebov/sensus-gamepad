//! gamepad.dll: a USB client driver for the pads of the Xbox One and later, loaded into the kernel by the unit's usbd.dll when one is
//! plugged in. A thread reads the pad and writes its state into shared memory (client/ihupad.h).
//!
//! It runs in the kernel, where a fault takes the unit down. So: packets are read in safe code (gip.rs), nothing may panic (the build fails
//! if a panic could be reached: `no_panic`), no floating point, and nothing that an app can write is believed.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(dead_code, unused_imports))]
mod gip;
mod shared;
mod usb;

#[cfg(not(test))]
mod driver {
    use crate::gip::{self, Got, State};
    use crate::shared::{Page, SIZE};
    use crate::usb::*;
    use core::cell::UnsafeCell;
    use core::ffi::c_void;
    use core::ptr::{null, null_mut};
    use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering::*};

    extern "C" {
        /// There is none. If the compiler leaves a way to a panic, this name stays open and driver/armdll.py refuses the driver.
        fn no_panic() -> !;
    }
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! {
        unsafe { no_panic() }
    }

    struct Pad {
        f: *const Funcs,
        input: Usb,
        output: Usb,
        /// told to end: stays set
        stop: Handle,
        got: Handle,
        sent: Handle,
        map: Handle,
        view: *mut c_void,
    }
    const NONE: Pad = Pad { f: null(), input: null_mut(), output: null_mut(), stop: null_mut(), got: null_mut(), sent: null_mut(), map: null_mut(), view: null_mut() };
    struct Place<T>(UnsafeCell<T>);
    // SAFETY: who may use what is said at each static
    unsafe impl<T> Sync for Place<T> {}

    /// One pad; a second one goes to the unit's dummy driver. Whoever set TAKEN writes PAD (attach, let_go); the thread, which lives between
    /// the two, reads it. The thread's own handle is apart, because it is known only when the thread may already run.
    static TAKEN: AtomicBool = AtomicBool::new(false);
    static THREAD: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
    static PAD: Place<Pad> = Place(UnsafeCell::new(NONE));
    /// The thread's alone, and the USB controller's while a transfer is under way.
    #[repr(align(64))]
    struct Buffer([u8; 64]);
    static IN: Place<Buffer> = Place(UnsafeCell::new(Buffer([0; 64])));
    static OUT: Place<Buffer> = Place(UnsafeCell::new(Buffer([0; 64])));

    unsafe extern "C" fn done(event: *mut c_void) -> u32 {
        event_modify(event, EVENT_SET);
        0
    }

    /// The thread's work, over the open pad.
    struct Work<'a> {
        pad: &'a Pad,
        f: &'a Funcs,
        page: Page,
        state: State,
        number: u8,
    }
    impl Work<'_> {
        /// One packet to the pad. False: it did not go, or the driver is to end.
        fn send(&mut self, packet: &[u8]) -> bool {
            // SAFETY: OUT is this thread's, and no transfer is under way: this function waits for the end of each
            unsafe {
                let out = &mut (*OUT.0.get()).0;
                let n = packet.len().min(out.len());
                for (to, from) in out.iter_mut().zip(packet) {
                    *to = *from;
                }
                if let [_, _, number @ 0, ..] = out {
                    self.number = gip::next(self.number);
                    *number = self.number;
                }
                event_modify(self.pad.sent, EVENT_RESET);
                let t = (self.f.interrupt)(self.pad.output, done, self.pad.sent, 0, n as u32, out.as_mut_ptr().cast(), 0);
                if t.is_null() {
                    say!("a packet was not taken: %d", last_error());
                    return false;
                }
                let r = wait_any(2, [self.pad.sent, self.pad.stop].as_ptr(), 0, 1000);
                if r != 0 {
                    (self.f.abort)(t, 0);
                }
                let (mut put, mut bad) = (0, 0);
                (self.f.status)(t, &mut put, &mut bad);
                (self.f.close)(t);
                if r != 0 || bad != 0 {
                    say!("packet %02x did not go: error %d, wait %d", packet.first().map_or(0, |b| *b as u32), bad, r);
                }
                r == 0 && bad == 0
            }
        }
        fn start(&mut self) {
            for p in gip::START {
                self.send(p);
            }
        }
        fn take(&mut self, packet: &[u8]) {
            let answer = gip::answer(packet);
            self.page.packet();
            match gip::read(packet, &self.state) {
                Got::State(s) => {
                    self.state = s;
                    self.page.write(true, &s);
                }
                Got::Hello => self.start(),
                Got::Other => (),
            }
            if let Some(a) = answer {
                self.send(&a);
            }
        }
        fn run(&mut self) {
            self.start();
            let mut bad_row = 0;
            loop {
                let (mut n, mut bad) = (0u32, 0u32);
                // SAFETY: IN is this thread's, and no transfer is under way here
                let r = unsafe {
                    event_modify(self.pad.got, EVENT_RESET);
                    // 0x280: from the pad, and fewer bytes than asked for are fine
                    let t = (self.f.interrupt)(self.pad.input, done, self.pad.got, 0x280, 64, IN.0.get().cast(), 0);
                    if t.is_null() {
                        say!("no read: %d", last_error());
                        self.page.error(last_error());
                        return;
                    }
                    let r = wait_any(2, [self.pad.stop, self.pad.got].as_ptr(), 0, FOR_EVER);
                    if r != 1 {
                        (self.f.abort)(t, 0);
                    }
                    (self.f.status)(t, &mut n, &mut bad);
                    (self.f.close)(t);
                    r
                };
                if r != 1 {
                    return;
                }
                if bad != 0 {
                    self.page.error(bad);
                    bad_row += 1;
                    if bad_row > 5 {
                        say!("read error %d, too often", bad);
                        return;
                    }
                    // SAFETY: the pipe is open until this thread has ended
                    unsafe { (self.f.reset_pipe)(self.pad.input) };
                    if unsafe { wait(self.pad.stop, 20) } == 0 {
                        return;
                    }
                    continue;
                }
                bad_row = 0;
                // a copy: taking a packet may send one, and the buffer is read again after that
                // SAFETY: the transfer is over
                let b = unsafe { (*IN.0.get()).0 };
                if let Some(packet) = b.get(..n as usize) {
                    self.take(packet);
                }
            }
        }
    }

    unsafe extern "C" fn thread(_: *mut c_void) -> u32 {
        let pad = &*PAD.0.get();
        if let Some(page) = Page::new(pad.view.cast()) {
            let mut w = Work { pad, f: &*pad.f, page, state: State::default(), number: 0 };
            w.page.write(true, &w.state);
            w.run();
            w.page.write(false, &State::default()); // no button stays held
        }
        say!("the thread ends");
        0
    }

    /// Ends the thread and gives everything back. The DLL goes after this, so nothing of it may still run.
    ///
    /// # Safety
    /// Only by whoever set TAKEN (attach) or the unit's word that the device is gone, which comes once.
    unsafe fn let_go() {
        let stop = (*PAD.0.get()).stop;
        if !stop.is_null() {
            event_modify(stop, EVENT_SET);
        }
        let t = THREAD.swap(null_mut(), AcqRel);
        if !t.is_null() {
            wait(t, FOR_EVER); // it waits for nothing without also waiting for `stop`
            close_handle(t);
        }
        // the thread has ended: PAD is ours alone
        let p = core::mem::replace(&mut *PAD.0.get(), NONE);
        for pipe in [p.input, p.output] {
            if !pipe.is_null() {
                ((*p.f).close_pipe)(pipe);
            }
        }
        if !p.view.is_null() {
            unmap_view(p.view);
        }
        for h in [p.map, p.stop, p.got, p.sent] {
            if !h.is_null() {
                close_handle(h);
            }
        }
        TAKEN.store(false, Release);
    }

    unsafe extern "C" fn notify(_: *mut c_void, code: u32, _: *mut u32, _: *mut u32) -> i32 {
        const CLOSE_DEVICE: u32 = 1;
        if code != CLOSE_DEVICE {
            return 0;
        }
        say!("pulled out");
        let_go();
        1
    }

    /// Opens what the thread needs and starts it. On false let_go() gives back what there is.
    unsafe fn open(device: Usb, f: *const Funcs, input: *const u8, output: *const u8) -> bool {
        let p = &mut *PAD.0.get();
        p.f = f;
        p.stop = create_event(null(), 1, 0, null());
        p.got = create_event(null(), 0, 0, null());
        p.sent = create_event(null(), 0, 0, null());
        p.map = create_mapping(!0usize as Handle, null(), 4, 0, SIZE, w!("IhuPad"));
        if !p.map.is_null() {
            p.view = map_view(p.map, 6, 0, 0, SIZE);
        }
        p.input = ((*f).open_pipe)(device, input);
        p.output = ((*f).open_pipe)(device, output);
        if [p.stop, p.got, p.sent, p.view, p.input, p.output].contains(&null_mut()) {
            return false;
        }
        let t = create_thread(null(), 0, thread, null_mut(), 0, null_mut());
        THREAD.store(t, Release);
        // last: from here on the unit may say that the pad is gone
        !t.is_null() && ((*f).register_notification)(device, notify, null_mut()) != 0
    }

    /// usbd.dll asks: is this device yours?
    ///
    /// # Safety
    /// For usbd.dll.
    #[no_mangle]
    pub unsafe extern "C" fn USBDeviceAttach(device: Usb, f: *const Funcs, _interface: *const c_void, _id: *const u16, mine: *mut i32, _settings: *const c_void, _: u32) -> i32 {
        *mine = 0;
        if *(f as *const u32) < NEEDED {
            say!("another unit's table: %d bytes", *(f as *const u32));
            return 0;
        }
        let d = ((*f).device_info)(device);
        if d.is_null() {
            return 0;
        }
        say!("%04x:%04x is plugged in", *(d.add(12) as *const u16) as u32, *(d.add(14) as *const u16) as u32);
        let Some((input, output)) = endpoints(d) else {
            say!("not a pad that this driver knows");
            return 0;
        };
        if TAKEN.swap(true, AcqRel) {
            say!("one pad is in already");
            return 0;
        }
        if !open(device, f, input, output) {
            say!("cannot be opened: %d", last_error());
            let_go();
            return 0;
        }
        *mine = 1;
        1
    }
    #[no_mangle]
    pub extern "C" fn USBInstallDriver(_: *const u16) -> i32 {
        1
    }
    #[no_mangle]
    pub extern "C" fn USBUnInstallDriver() -> i32 {
        1
    }
}
