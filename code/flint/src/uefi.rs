//! What the firmware can do for us. Only the parts that flint uses.

use crate::protocols::Guid;

/// The firmware's answer to a request. Zero means that it worked.
pub type Status = usize;

/// Two ways to say "I do not trust this program".
pub const ACCESS_DENIED: Status = 1 << 63 | 15;
pub const SECURITY_VIOLATION: Status = 1 << 63 | 26;

/// The firmware's ticket for a thing: a program, a disk.
pub type Handle = usize;

/// Something that the firmware can wait for.
pub type Event = usize;

/// The list that the firmware hands to flint.
#[repr(C)]
pub struct SystemTable {
    _about_the_firmware: [usize; 5],
    _keyboard_number: usize,
    pub input: &'static TextInput,
    _screen_number: usize,
    pub output: &'static TextOutput,
    _errors: [usize; 2],
    _runtime: usize,
    pub boot: &'static BootServices,
}

/// The part of the list that is about writing on the screen.
#[repr(C)]
pub struct TextOutput {
    _reset: usize,
    pub output_string:
        unsafe extern "efiapi" fn(&TextOutput, *const u16) -> Status,
    _modes: [usize; 3],
    pub set_attribute: extern "efiapi" fn(&TextOutput, usize) -> Status,
    pub clear_screen: extern "efiapi" fn(&TextOutput) -> Status,
    pub set_cursor_position:
        extern "efiapi" fn(&TextOutput, column: usize, row: usize) -> Status,
}

/// The part of the list that is about the keyboard.
#[repr(C)]
pub struct TextInput {
    _reset: usize,
    pub read_key: extern "efiapi" fn(&TextInput, &mut KeyPress) -> Status,
    pub wait_for_key: Event,
}

/// Keys with a letter fill `letter`; arrows and the like fill `special`.
#[repr(C)]
#[derive(Default)]
pub struct KeyPress {
    pub special: u16,
    pub letter: u16,
}

/// What the firmware does for a bootloader.
#[repr(C)]
pub struct BootServices {
    _header: [usize; 3],
    _priorities: [usize; 2],
    pub allocate_pages: extern "efiapi" fn(
        how: u32,
        kind: u32,
        pages: usize,
        address: &mut u64,
    ) -> Status,
    _free_pages: usize,
    pub get_memory_map: unsafe extern "efiapi" fn(
        size: &mut usize,
        room: *mut u8,
        ticket: &mut usize,
        line_length: &mut usize,
        version: &mut u32,
    ) -> Status,
    _small_memory: [usize; 2],
    pub create_event: extern "efiapi" fn(
        kind: u32,
        priority: usize,
        function: usize,
        context: usize,
        &mut Event,
    ) -> Status,
    pub set_timer: extern "efiapi" fn(Event, kind: u32, time: u64) -> Status,
    pub wait_for_event: unsafe extern "efiapi" fn(
        count: usize,
        events: *const Event,
        which: &mut usize,
    ) -> Status,
    _signal_event: usize,
    pub close_event: extern "efiapi" fn(Event) -> Status,
    _check_event: usize,
    pub install_protocol: unsafe extern "efiapi" fn(
        thing: &mut Handle,
        &Guid,
        kind: u32,
        table: usize,
    ) -> Status,
    _reinstall_protocol: usize,
    pub uninstall_protocol:
        extern "efiapi" fn(thing: Handle, &Guid, table: usize) -> Status,
    pub handle_protocol:
        unsafe extern "efiapi" fn(Handle, &Guid, *mut usize) -> Status,
    _find_things: [usize; 2],
    pub locate_handle: unsafe extern "efiapi" fn(
        how: u32,
        &Guid,
        nothing: usize,
        size: &mut usize,
        list: *mut Handle,
    ) -> Status,
    _find_other_things: [usize; 2],
    pub load_image: unsafe extern "efiapi" fn(
        from_boot_list: bool,
        flint: Handle,
        path: usize,
        file: *const u8,
        size: usize,
        program: &mut Handle,
    ) -> Status,
    pub start_image: extern "efiapi" fn(
        program: Handle,
        text_size: usize,
        text: usize,
    ) -> Status,
    _exit: usize,
    _unload_image: usize,
    pub exit_boot_services:
        extern "efiapi" fn(flint: Handle, ticket: usize) -> Status,
    _count_and_stall: [usize; 2],
    pub set_watchdog: extern "efiapi" fn(
        seconds: usize,
        code: u64,
        text_size: usize,
        text: usize,
    ) -> Status,
    _connect_and_open: [usize; 5],
    _lists: [usize; 2],
    pub locate_protocol: unsafe extern "efiapi" fn(
        &Guid,
        nothing: usize,
        table: *mut usize,
    ) -> Status,
}
