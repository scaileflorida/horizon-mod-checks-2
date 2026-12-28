//! The language and country the computer writes its numbers in, found as Java finds them (`java_props_md.c`,
//! `java_props_macosx.c`): `en_US`, `sr_Latn_RS`. The game's own language setting has no say in it.
use crate::numbers::{STYLES, Style, USUAL};

/// How Java writes numbers for this place.
pub fn style(place: &str) -> Style {
    let find = |key: &str| {
        let at = STYLES.binary_search_by(|(known, _)| (*known).cmp(key)).ok()?;
        Some(STYLES[at].1)
    };
    let mut parts = place.split('_');
    let language = parts.next().unwrap_or("");
    let rest: Vec<_> = parts.collect();
    let script = rest.first().filter(|part| part.len() == 4);
    let country = rest.get(usize::from(script.is_some()));
    script
        .and_then(|script| {
            country
                .and_then(|country| find(&format!("{language}_{script}_{country}")))
                .or_else(|| find(&format!("{language}_{script}")))
        })
        .or_else(|| find(&format!("{language}_{}", country?)))
        .or_else(|| find(language))
        .unwrap_or(USUAL)
}

/// A place as the computer names it, `de-DE_phoneb` or `de_DE.UTF-8@euro`, as `de_DE`.
fn tidy(name: &str, end: &[char]) -> String {
    name.split(end).next().unwrap_or("").replace('-', "_")
}

#[cfg(windows)]
pub fn place() -> String {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, size: i32) -> i32;
    }
    let mut name = [0u16; 85];
    // SAFETY: the buffer is as long as the call is told, and 85 is the longest a name can be.
    let length = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), 85) };
    let length = usize::try_from(length).unwrap_or(0).saturating_sub(1);
    tidy(&String::from_utf16_lossy(&name[..length]), &['_'])
}

#[cfg(target_os = "macos")]
pub fn place() -> String {
    use std::ffi::{CStr, c_char, c_void};
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFLocaleCopyCurrent() -> *const c_void;
        fn CFLocaleGetIdentifier(locale: *const c_void) -> *const c_void;
        fn CFStringGetCString(text: *const c_void, to: *mut c_char, size: isize, encoding: u32) -> u8;
        fn CFRelease(what: *const c_void);
    }
    const UTF8: u32 = 0x0800_0100;
    let mut name = [0; 128];
    // SAFETY: the identifier belongs to the locale, which is let go only after it was copied into a buffer as long as
    // the call is told.
    let copied = unsafe {
        let locale = CFLocaleCopyCurrent();
        if locale.is_null() {
            return String::new();
        }
        let copied = CFStringGetCString(CFLocaleGetIdentifier(locale), name.as_mut_ptr(), 128, UTF8);
        CFRelease(locale);
        copied
    };
    if copied == 0 {
        return String::new();
    }
    // SAFETY: the call above ended the text with a zero.
    let name = unsafe { CStr::from_ptr(name.as_ptr()) };
    tidy(&name.to_string_lossy(), &['@'])
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn place() -> String {
    let set = |name| std::env::var(name).ok().filter(|value| !value.is_empty());
    let name = set("LC_ALL").or_else(|| set("LC_CTYPE")).or_else(|| set("LANG"));
    name.filter(|name| installed(name)).map_or_else(String::new, |name| tidy(&name, &['.', '@']))
}

/// Whether the computer has this place's files. Without them Java writes numbers in the plain English way.
#[cfg(target_os = "linux")]
fn installed(name: &str) -> bool {
    use std::ffi::{CString, c_char, c_int, c_void};
    unsafe extern "C" {
        fn newlocale(mask: c_int, name: *const c_char, base: *mut c_void) -> *mut c_void;
        fn freelocale(locale: *mut c_void);
    }
    const LETTERS: c_int = 1; // LC_CTYPE_MASK
    let Ok(name) = CString::new(name) else {
        return false;
    };
    // SAFETY: the name ends with a zero, no older locale is given, and only what was made is freed.
    unsafe {
        let made = newlocale(LETTERS, name.as_ptr(), std::ptr::null_mut());
        if !made.is_null() {
            freelocale(made);
        }
        !made.is_null()
    }
}
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn installed(_: &str) -> bool {
    true
}
