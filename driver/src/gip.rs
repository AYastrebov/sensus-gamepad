//! The packets of the Xbox One pads (GIP), as Microsoft's published document and Linux' xpad.c have them; no code of either is here.
//! A packet: kind, options, number, length of what follows. No unsafe code, and nothing here can panic (driver/armdll.py sees to that).
#![forbid(unsafe_code)]

/// What an app gets: `PadState` in client/ihupad.h.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct State {
    pub buttons: u32,
    pub lt: i16,
    pub rt: i16,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}
const XBOX: u32 = 0x1_0000;

/// What to do about a packet.
#[derive(PartialEq, Eq, Debug)]
pub enum Got {
    /// the state is another one now
    State(State),
    /// the pad has just woken up and wants to be started
    Hello,
    /// nothing to do
    Other,
}

/// Start: power on, the mode that the One S and later want, the light behind the button. The third byte is the packet's number.
pub const START: [&[u8]; 3] = [&[0x05, 0x20, 0, 1, 0x00], &[0x05, 0x20, 0, 0x0f, 0x06], &[0x0a, 0x20, 0, 3, 0x00, 0x01, 0x14]];

/// A packet that came while `now` was the state.
pub fn read(packet: &[u8], now: &State) -> Got {
    match *packet {
        [0x20, _, _, _, b0, b1, a, b, c, d, e, f, g, h, i, j, k, l, ..] => {
            let le = |low, high| i16::from_le_bytes([low, high]);
            let buttons = (now.buttons & XBOX) | (b0 & 0xfc) as u32 | (b1 as u32) << 8;
            Got::State(State { buttons, lt: le(a, b), rt: le(c, d), lx: le(e, f), ly: le(g, h), rx: le(i, j), ry: le(k, l) })
        }
        [0x07, _, _, _, on, ..] => Got::State(State { buttons: (now.buttons & !XBOX) | if on & 1 != 0 { XBOX } else { 0 }, ..*now }),
        [0x02, _, _, _, ..] => Got::Hello,
        _ => Got::Other,
    }
}

/// The answer to a packet that wants one, else it comes again and again. It has that packet's number.
pub fn answer(packet: &[u8]) -> Option<[u8; 13]> {
    match *packet {
        [kind, options, number, length, ..] if options & 0x10 != 0 => Some([0x01, 0x20, number, 9, 0, kind, 0x20, length, 0, 0, 0, 0, 0]),
        _ => None,
    }
}

/// The next number of a packet of ours: 1 to 255, never 0.
pub fn next(number: u8) -> u8 {
    number.checked_add(1).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    const REST: State = State { buttons: 0, lt: 0, rt: 0, lx: 0, ly: 0, rx: 0, ry: 0 };

    #[test]
    fn buttons_and_sticks() {
        let p = [0x20, 0, 9, 14, 0x13, 0x08, 0xff, 3, 1, 0, 0, 0x80, 0xff, 0x7f, 0xfe, 0xff, 2, 0];
        let s = State { buttons: 0x810, lt: 1023, rt: 1, lx: -32768, ly: 32767, rx: -2, ry: 2 };
        assert_eq!(read(&p, &REST), Got::State(s));
        assert_eq!(read(&[&p[..], &[7; 20]].concat(), &REST), Got::State(s)); // a longer one of a later pad
        assert_eq!(read(&p, &State { buttons: XBOX, ..REST }), Got::State(State { buttons: 0x1_0810, ..s })); // the Xbox button stays held
    }
    #[test]
    fn the_xbox_button_comes_alone() {
        let held = State { buttons: 0x10, lx: 5, ..REST };
        let down = Got::State(State { buttons: 0x1_0010, ..held });
        assert_eq!(read(&[7, 0x30, 1, 2, 1, 0x5b], &held), down);
        assert_eq!(read(&[7, 0x30, 1, 2, 0, 0x5b], &State { buttons: 0x1_0010, ..held }), Got::State(held));
        assert_eq!(answer(&[7, 0x30, 0x2a, 2, 1, 0x5b]), Some([1, 0x20, 0x2a, 9, 0, 7, 0x20, 2, 0, 0, 0, 0, 0]));
    }
    #[test]
    fn others_and_broken_ones() {
        assert_eq!(read(&[2, 0x20, 1, 28, 0], &REST), Got::Hello);
        assert_eq!(read(&[3, 0x20, 1, 4, 0x80, 0, 0, 0], &REST), Got::Other);
        assert_eq!(answer(&[3, 0x20, 1, 4]), None);
        // every length and every kind: no panic, and too short a report changes nothing
        for kind in 0..=255 {
            for n in 0..=64 {
                let mut p = vec![0xff; n];
                if let Some(k) = p.first_mut() { *k = kind }
                let g = read(&p, &REST);
                if n < 18 && kind == 0x20 { assert_eq!(g, Got::Other) }
                assert_eq!(answer(&p).is_some(), n >= 4);
            }
        }
        assert_eq!((next(0), next(254), next(255)), (1, 255, 1));
    }
}
