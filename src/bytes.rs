//! Copying, setting and comparing bytes before the system's functions are there.
//!
//! On Macs with Apple silicon, finding each of them takes about a microsecond. Until
//! then, a few bytes are long done. So these functions only leave it to the system
//! if there are many.
//!
//! On Linux the C library first has to find out which of its versions suits the
//! processor, and turbofuck starts before that. The compiler may call any of these
//! functions, even for a loop that only does the same. See `start` for both.

#[cfg_attr(target_arch = "aarch64", path = "bytes/arm64.rs")]
#[cfg_attr(target_arch = "x86_64", path = "bytes/x86_64.rs")]
mod functions;

/// What the linker calls a function. On Linux it sends all calls there, as `build.rs`
/// tells it.
#[cfg(all(apple_silicon, not(test)))]
macro_rules! name {
    ($name:literal) => {
        concat!("_", $name)
    };
}
#[cfg(all(static_linux, not(test)))]
macro_rules! name {
    ($name:literal) => {
        concat!("__wrap_", $name)
    };
}
/// Tests have the system's functions too.
#[cfg(all(apple_silicon, test))]
macro_rules! name {
    ($name:literal) => {
        concat!("_own_", $name)
    };
}
#[cfg(all(static_linux, test))]
macro_rules! name {
    ($name:literal) => {
        concat!("own_", $name)
    };
}

/// Starts the section for what every program needs.
#[cfg(apple_silicon)]
macro_rules! section {
    () => {
        concat!(".section ", env!("START_SECTION"))
    };
}
#[cfg(static_linux)]
macro_rules! section {
    () => {
        concat!(".section ", env!("START_SECTION"), ",\"ax\"")
    };
}

pub(crate) use {name, section};

#[cfg(test)]
mod tests {
    /// Gives the system's functions other names.
    macro_rules! system {
        ($jump:literal, $($name:literal is $function:literal),*) => {
            std::arch::global_asm!(
                ".text",
                ".p2align 2",
                $(
                    concat!(".globl ", $name),
                    concat!($name, ": ", $jump, " ", $function),
                )*
            );
        };
    }

    #[cfg(apple_silicon)]
    system!("b", "_system_memmove" is "_memmove", "_system_memset" is "_memset");
    #[cfg(static_linux)]
    macro_rules! wrapped {
        ($jump:literal) => {
            system!(
                $jump,
                "__wrap_memcpy" is "__real_memcpy",
                "__wrap_memmove" is "__real_memmove",
                "__wrap_memset" is "__real_memset",
                "__wrap_memcmp" is "__real_memcmp",
                "__wrap_bcmp" is "__real_bcmp",
                "__wrap_strlen" is "__real_strlen"
            );
        };
    }
    #[cfg(all(static_linux, target_arch = "aarch64"))]
    wrapped!("b");
    #[cfg(all(static_linux, target_arch = "x86_64"))]
    wrapped!("jmp");

    unsafe extern "C" {
        fn own_memcpy(to: *mut u8, from: *const u8, count: usize) -> *mut u8;
        fn own_memmove(to: *mut u8, from: *const u8, count: usize) -> *mut u8;
        fn own_memset(at: *mut u8, value: i32, count: usize) -> *mut u8;
        #[cfg(apple_silicon)]
        fn own_bzero(at: *mut u8, count: usize);
        #[cfg(static_linux)]
        fn own_memcmp(one: *const u8, other: *const u8, count: usize) -> i32;
        #[cfg(static_linux)]
        fn own_bcmp(one: *const u8, other: *const u8, count: usize) -> i32;
        #[cfg(static_linux)]
        fn own_strlen(text: *const u8) -> usize;
    }

    /// From here on, a Mac leaves it to the system.
    const MANY: usize = 1 << 15;

    /// Every number of bytes that's special, and a few around it.
    fn counts() -> impl Iterator<Item = usize> {
        (0..200).chain(MANY - 40..MANY + 40).chain([3 * MANY])
    }

    fn some_bytes(count: usize) -> Vec<u8> {
        (0..count).map(|i| (i * 7 + i / 251) as u8 | 1).collect()
    }

    #[test]
    fn exactly_these_bytes_are_copied() {
        for count in counts() {
            for (to, from) in [(0, 0), (1, 0), (0, 1), (5, 11), (15, 16)] {
                let source = some_bytes(count + 32);
                let mut copy = vec![0; count + 32];
                let mut expected = copy.clone();
                expected[to..][..count].copy_from_slice(&source[from..][..count]);
                let at = copy[to..].as_mut_ptr();
                let result = unsafe { own_memcpy(at, source[from..].as_ptr(), count) };
                assert_eq!(result, at);
                assert!(copy == expected, "{count} bytes from {from} to {to}");
            }
        }
    }

    #[test]
    fn bytes_can_move_by_less_than_there_are() {
        for count in counts() {
            for by in [0, 1, 2, 3, 7, 8, 15, 16, 31, 32, 33, 64, 100] {
                for (to, from) in [(0, by), (by, 0)] {
                    let mut bytes = some_bytes(count + 100);
                    let mut expected = bytes.clone();
                    expected.copy_within(from..from + count, to);
                    let start = bytes.as_mut_ptr();
                    let result = unsafe { own_memmove(start.add(to), start.add(from), count) };
                    assert_eq!(result.addr(), start.addr() + to);
                    assert!(bytes == expected, "{count} bytes from {from} to {to}");
                }
            }
        }
    }

    #[test]
    fn exactly_these_bytes_are_set() {
        for count in counts() {
            for start in [0, 1, 8, 15] {
                for value in [0, 0x5a, 0xff] {
                    let mut bytes = some_bytes(count + 32);
                    let mut expected = bytes.clone();
                    expected[start..][..count].fill(value);
                    let at = bytes[start..].as_mut_ptr();
                    // Only the lowest 8 bits count.
                    let wide = i32::from(value) | 0x1200;
                    assert_eq!(unsafe { own_memset(at, wide, count) }, at);
                    assert!(bytes == expected, "{count} times {value} from {start} on");
                    #[cfg(apple_silicon)]
                    if value == 0 {
                        let mut bytes = some_bytes(count + 32);
                        unsafe { own_bzero(bytes[start..].as_mut_ptr(), count) };
                        assert!(bytes == expected, "{count} zeros from {start} on");
                    }
                }
            }
        }
    }

    #[cfg(static_linux)]
    #[test]
    fn the_first_byte_that_differs_decides() {
        for count in counts() {
            let one = some_bytes(count + 1);
            let compare = |other: &[u8]| unsafe {
                let result = own_memcmp(one.as_ptr(), other.as_ptr(), count);
                let same = own_bcmp(one.as_ptr(), other.as_ptr(), count) == 0;
                assert_eq!(same, result == 0, "{count} bytes");
                result.signum()
            };
            // What comes after these bytes doesn't count.
            let mut other = one.clone();
            other[count] ^= 0xff;
            assert_eq!(compare(&other), 0, "{count} bytes");
            for at in [
                0,
                1,
                7,
                8,
                15,
                16,
                17,
                31,
                32,
                count / 2,
                count.saturating_sub(1),
            ] {
                if at < count {
                    for value in [0, 0xff] {
                        let mut other = one.clone();
                        other[at] = value;
                        other[count - 1] ^= 0x80;
                        let expected = one[..count].cmp(&other[..count]) as i32;
                        assert_eq!(compare(&other), expected, "{at} of {count} bytes");
                    }
                }
            }
        }
    }

    #[cfg(static_linux)]
    #[test]
    fn text_ends_at_the_first_zero() {
        for count in counts() {
            let mut text = some_bytes(count + 2);
            text[count] = 0;
            assert_eq!(unsafe { own_strlen(text.as_ptr()) }, count);
        }
    }
}
