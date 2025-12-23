#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeId {
    INVALID,
    BOOLEAN,
    TINYINT,
    SMALLINT,
    INTEGER,
    BIGINT,
    DECIMAL,
    VARCHAR,
    TIMESTAMP,
    VECTOR,
}

pub trait Limits {
    const MIN: Self;
    const MAX: Self;
}

impl TypeId {
    pub const fn get_type_size(&self) -> usize {
        match self {
            TypeId::INVALID => 0,
            TypeId::BOOLEAN => 1,
            TypeId::TINYINT => 1,
            TypeId::SMALLINT => 2,
            TypeId::INTEGER => 4,
            TypeId::BIGINT => 8,
            TypeId::DECIMAL => 16,
            TypeId::VARCHAR => 32,
            TypeId::TIMESTAMP => 8,
            TypeId::VECTOR => 16,
        }
    }
}
