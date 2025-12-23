use crate::r#type::{type_id::TypeId, value::Value};

#[allow(non_camel_case_types)]
type hash_type = usize;

const HASH_SIZE: usize = size_of::<hash_type>();
const PRIME_FACTOR: hash_type = 10000019;

#[inline]
pub fn hash_bytes(bytes: &[u8], len: usize) -> hash_type {
    bytes.iter().take(len).fold(len, |hash, &byte| {
        ((hash << 5) ^ (hash >> 27)) ^ byte as hash_type
    })
}

#[inline]
pub fn combine_hashes(l: hash_type, r: hash_type) -> hash_type {
    let mut buffer = std::mem::MaybeUninit::<[u8; HASH_SIZE * 2]>::uninit();
    let buffer_ptr = buffer.as_mut_ptr() as *mut u8;
    let buffer = unsafe {
        std::ptr::copy_nonoverlapping(&l as *const hash_type as *const u8, buffer_ptr, HASH_SIZE);
        std::ptr::copy_nonoverlapping(
            &r as *const hash_type as *const u8,
            buffer_ptr.add(HASH_SIZE),
            HASH_SIZE,
        );
        buffer.assume_init()
    };
    hash_bytes(&buffer, HASH_SIZE * 2)
}

#[inline]
pub fn sum_hashes(l: hash_type, r: hash_type) -> hash_type {
    (l % PRIME_FACTOR) + (r % PRIME_FACTOR) % PRIME_FACTOR
}

#[inline]
#[allow(unsafe_op_in_unsafe_fn)]
pub unsafe fn hash<T>(value: &T) -> hash_type {
    hash_bytes(
        std::slice::from_raw_parts(value as *const T as *const u8, size_of::<T>()),
        size_of::<T>(),
    )
}

#[inline]
#[allow(unsafe_op_in_unsafe_fn)]
pub unsafe fn hash_ptr<T>(ptr: *const T) -> hash_type {
    hash_bytes(
        std::slice::from_raw_parts(ptr as *const u8, HASH_SIZE),
        HASH_SIZE,
    )
}

// #[inline]
// pub fn hash_value(val: Value) -> hash_type {
//     match val.type_id() {
//         // TypeId::TINYINT => unsafe { hash(val.inner()) },
//         _ => unimplemented!(),
//     }
// }
