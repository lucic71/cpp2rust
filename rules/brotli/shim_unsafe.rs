// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(non_snake_case)]

use crate::{
    BROTLI_DECODER_RESULT_ERROR, BROTLI_DECODER_RESULT_SUCCESS, BrotliDecoderErrorCode,
    BrotliDecoderResult, BrotliDecoderState, BrotliEncoderMode, compress, decoder_result,
    decompress,
};
use brotli_decompressor::BrotliDecompressStream;

// Raw pointer versions of the above for the unsafe model.

unsafe fn raw_slice<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }
}

unsafe fn raw_slice_mut<'a>(ptr: *mut u8, len: usize) -> &'a mut [u8] {
    if len == 0 {
        &mut []
    } else {
        unsafe { std::slice::from_raw_parts_mut(ptr, len) }
    }
}

/// # Safety
///
/// Same contract as C's `BrotliEncoderCompress`.
pub unsafe fn BrotliEncoderCompress_unsafe(
    quality: i32,
    lgwin: i32,
    mode: BrotliEncoderMode,
    input_size: usize,
    input_buffer: *const u8,
    encoded_size: *mut usize,
    encoded_buffer: *mut u8,
) -> i32 {
    unsafe {
        let input = raw_slice(input_buffer, input_size);
        match compress(quality, lgwin, mode, input, *encoded_size) {
            Some(out) => {
                raw_slice_mut(encoded_buffer, out.len()).copy_from_slice(&out);
                *encoded_size = out.len();
                1
            }
            None => {
                *encoded_size = 0;
                0
            }
        }
    }
}

/// # Safety
///
/// Same contract as C's `BrotliDecoderDecompress`.
pub unsafe fn BrotliDecoderDecompress_unsafe(
    encoded_size: usize,
    encoded_buffer: *const u8,
    decoded_size: *mut usize,
    decoded_buffer: *mut u8,
) -> BrotliDecoderResult {
    unsafe {
        match decompress(raw_slice(encoded_buffer, encoded_size), *decoded_size) {
            Some(out) => {
                raw_slice_mut(decoded_buffer, out.len()).copy_from_slice(&out);
                *decoded_size = out.len();
                BROTLI_DECODER_RESULT_SUCCESS
            }
            None => BROTLI_DECODER_RESULT_ERROR,
        }
    }
}

pub fn BrotliDecoderCreateInstance_unsafe() -> *mut BrotliDecoderState {
    Box::into_raw(Box::default())
}

/// # Safety
///
/// Same contract as C's `BrotliDecoderDestroyInstance`.
pub unsafe fn BrotliDecoderDestroyInstance_unsafe(state: *mut BrotliDecoderState) {
    if !state.is_null() {
        drop(unsafe { Box::from_raw(state) });
    }
}

/// # Safety
///
/// Same contract as C's `BrotliDecoderDecompressStream`.
pub unsafe fn BrotliDecoderDecompressStream_unsafe(
    state: *mut BrotliDecoderState,
    available_in: *mut usize,
    next_in: *mut *const u8,
    available_out: *mut usize,
    next_out: *mut *mut u8,
    total_out: *mut usize,
) -> BrotliDecoderResult {
    unsafe {
        let input = raw_slice(*next_in, *available_in);
        let output = if next_out.is_null() {
            &mut []
        } else {
            raw_slice_mut(*next_out, *available_out)
        };
        let mut input_offset = 0;
        let mut output_offset = 0;
        let mut total = 0;
        let result = BrotliDecompressStream(
            &mut *available_in,
            &mut input_offset,
            input,
            &mut *available_out,
            &mut output_offset,
            output,
            &mut total,
            &mut (*state).state,
        );
        *next_in = (*next_in).wrapping_add(input_offset);
        if !next_out.is_null() {
            *next_out = (*next_out).wrapping_add(output_offset);
        }
        if !total_out.is_null() {
            *total_out = total;
        }
        decoder_result(result)
    }
}

/// # Safety
///
/// Same contract as C's `BrotliDecoderTakeOutput`: the returned buffer is owned
/// by the state, and valid until the next call on it.
pub unsafe fn BrotliDecoderTakeOutput_unsafe(
    state: *mut BrotliDecoderState,
    size: *mut usize,
) -> *const u8 {
    unsafe {
        brotli_decompressor::BrotliDecoderTakeOutput(&mut (*state).state, &mut *size).as_ptr()
    }
}

/// # Safety
///
/// Same contract as C's `BrotliDecoderGetErrorCode`.
pub unsafe fn BrotliDecoderGetErrorCode_unsafe(
    state: *const BrotliDecoderState,
) -> BrotliDecoderErrorCode {
    unsafe { (*state).state.error_code as BrotliDecoderErrorCode }
}
