use crate::r#type::type_id::TypeId;

pub struct Value {
    inner: ValInner,
    type_id: TypeId,
}

impl Value {
    // #[inline]
    // pub fn inner(&self) -> &ValInner {
    //     &self.inner
    // }

    // #[inline]
    // pub fn inner_mut(&mut self) -> &mut ValInner {
    //     &mut self.inner
    // }

    #[inline]
    pub fn get_type_id(&self) -> TypeId {
        unimplemented!()
    }
}

///TODO: enum label cost
enum ValEnum {
    Boolean(bool),
    TinyInt(i8),
    SmallInt(i16),
    Integer(i32),
    Bigint(i64),
    Decimal(f64),
    Timestamp(u64),
    Varlen(*mut u8),
    ConstVarlen(*const u8),
}

type OptVal = Option<ValEnum>;

impl ValEnum {
    // pub fn cast_as()
}

union ValInner {
    Boolean: bool,
    TinyInt: i8,
    SmallInt: i16,
    Integer: i32,
    Bigint: i64,
    Decimal: f64,
    Timestamp: u64,
    Varlen: *mut u8,
    const_varlen: *const u8,
}

impl ValInner {}

/// Access the raw varlen data stored from the tuple storage
pub unsafe fn get_data(val: &Value) -> *const u8 {
    unimplemented!()
}

/// Get the storage size of the value.
pub fn get_storage_size(val: &Value) -> u32 {
    unimplemented!()
}
