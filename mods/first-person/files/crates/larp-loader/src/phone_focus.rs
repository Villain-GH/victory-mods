//! The phone call's blur in first person.
//!
//! With the phone at the face (a call answered, first person) the title pulls the depth of field's
//! focus distance to about 0.12 m, which blurs the whole world; in third person the phone is far
//! from the camera and nothing blurs. The focus distance is kept in several copies; these seven
//! are in the title image's data, so they are at the same address in every run of this build (found
//! by moving Photo Studio's focus distance slider, 0.20 to 20 m, and following the number). Their
//! values: 0.25 to 0.85 m while playing, about 0.7 m with the phone up and ringing, about 0.12 m
//! with it at the face.
//!
//! While a copy is below [`NEAR`] it is made [`FAR`] (Photo Studio's largest): the world stays
//! sharp through the call; the phone's screen, up and ringing, keeps the title's focus. Where the
//! title writes the copies was not found, so a thread of ours watches them (every millisecond,
//! seven floats).

use std::time::Duration;

/// The copies' offsets in the title image.
const COPIES: [usize; 7] = [0x919_9b00, 0x919_9c00, 0x91a_b950, 0x91a_ba50, 0xa02_cfb4, 0xa94_d8e4, 0xa94_d994];
/// Below this (metres) a copy is the call's: Photo Studio's smallest is 0.20.
const NEAR: f32 = 0.19;
/// The phone held out on speaker: 0.3 to 0.4. Reading texts is 0.25 and stays untouched, which is why
/// this is a band of its own and not a higher `NEAR`. In play the title moves it through 0.25 to 0.85:
/// forcing the band there only makes the world sharp.
const SPEAKER: std::ops::Range<f32> = 0.3..0.5;
/// What such a copy is made (metres).
const FAR: f32 = 20.0;

/// What a copy holding `now` is made, if it is to be changed.
fn made(now: f32) -> Option<f32> {
    ((now > 0.0 && now < NEAR) || SPEAKER.contains(&now)).then_some(FAR)
}

/// Starts the watch over the image of `size` bytes at `base`. Call only for the build the offsets are
/// of (the first-person hook has just checked its bytes), with the image staying mapped.
pub fn start(base: usize, size: usize) -> Result<(), String> {
    if COPIES.iter().any(|&at| at + 4 > size) {
        return Err("outside the image".into());
    }
    let copies = COPIES.map(|at| base + at);
    let watch = move || loop {
        for at in copies {
            let copy = at as *mut f32;
            // SAFETY: a float in the image's writable data (inside the image, checked above), which
            // the title's threads write as well; a torn or stale read only skips one pass.
            unsafe {
                if let Some(far) = made(copy.read_volatile()) {
                    copy.write_volatile(far);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    std::thread::Builder::new().name("larp-phone-focus".into()).spawn(watch).map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_calls_close_focus_is_made_far() {
        assert_eq!(made(0.12), Some(FAR));
        assert_eq!(made(0.1175), Some(FAR));
        // The phone held out on speaker.
        assert_eq!(made(0.319), Some(FAR));
        assert_eq!(made(0.389), Some(FAR));
        // Reading texts: left as it is.
        assert_eq!(made(0.25), None);
        // Playing, the phone ringing, Photo Studio's smallest and its largest: left as they are.
        for now in [0.25, 0.73, 0.84, 0.20, 0.5, 20.0, 1000.0] {
            assert_eq!(made(now), None, "{now}");
        }
        // Unset or not a number.
        assert_eq!(made(0.0), None);
        assert_eq!(made(f32::NAN), None);
        assert_eq!(made(-1.0), None);
    }
}
