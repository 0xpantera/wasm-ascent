#[allow(invalid_null_arguments)]
#[unsafe(no_mangle)]
pub fn greet(ptr: i32, len: i32) {
    let hallo = "Hallo, ";

    let input_ptr = ptr as *mut u8;
    let input_len = len as usize;

    let new_len = input_len + hallo.len();

    let output = unsafe { core::slice::from_raw_parts_mut(0 as *mut u8, new_len) };

    output[..hallo.len()].copy_from_slice(hallo.as_bytes());
    output[hallo.len()..]
        .copy_from_slice(unsafe { core::slice::from_raw_parts(input_ptr, input_len) })
}
